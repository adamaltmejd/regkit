//! The order table (DESIGN.md, "Fetch"): one row per ordered column and stretch of days,
//! kept beside the saved answers, and what a catalog release changed in it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use reg_core::days::{self, Span};
use reg_core::issue::Period;
use reg_core::manifest::Manifest;
use reg_core::project::{CatalogSource, ProjectData, Source};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Refusal;
use crate::compile::{Order, load_answers};
use crate::input::{Entry, LogicalOrder, Segment};
use crate::spec::Code;

pub(crate) const TABLE: &str = "order_table.csv";
pub(crate) const CHANGES: &str = "order_changes.txt";

/// The span of a timeless table, and of a `_default` period.
const ALWAYS: Span = (i64::MIN, i64::MAX);

/// A fact the order or the segments do not state is an empty string.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Row {
    source: String,
    table: String,
    release: String,
    column: String,
    /// The first and last day, both blank for a timeless table.
    from: String,
    to: String,
    variable: String,
    variable_name: String,
    #[serde(rename = "row_key")]
    is_key: String,
    #[serde(rename = "type")]
    dtype: String,
    value_set: String,
    classification: String,
    identifier: String,
    sensitive: String,
    date_form: String,
    code_spelling: String,
}

impl Row {
    fn span(&self) -> Span {
        span(&Period {
            start: Some(self.from.clone()).filter(|d| !d.is_empty()),
            end: Some(&self.to)
                .filter(|d| !d.is_empty())
                .map(|d| reg_core::next_iso_day(d)),
        })
    }

    /// One column of one release; the catalog may change only a name's letter case.
    fn key(&self) -> (&str, String) {
        (&self.release, reg_core::fold_identity(&self.column))
    }
}

fn span(period: &Period) -> Span {
    let day = |d: &Option<String>, open| {
        d.as_deref()
            .and_then(reg_core::iso_day_number)
            .unwrap_or(open)
    };
    (day(&period.start, ALWAYS.0), day(&period.end, ALWAYS.1))
}

fn iso(day: i64) -> String {
    let (y, m, d) = reg_core::civil_from_days(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The stretches between consecutive bounds of `spans`: none of them starts or ends
/// inside one.
fn stretches(spans: impl IntoIterator<Item = Span>) -> Vec<Span> {
    let bounds: BTreeSet<i64> = spans.into_iter().flat_map(|(a, b)| [a, b]).collect();
    let bounds: Vec<i64> = bounds.into_iter().collect();
    bounds.windows(2).map(|w| (w[0], w[1])).collect()
}

fn holds(span: Span, (a, b): Span) -> bool {
    span.0 <= a && b <= span.1
}

fn yes_no(flag: Option<bool>) -> String {
    flag.map_or("", |f| if f { "yes" } else { "no" }).to_owned()
}

/// (source, table, release, column, variable).
type ColumnId<'a> = [&'a str; 5];

/// What the order says of one column: its entries and its row-key stretches, the latter
/// with the variable's name.
#[derive(Default)]
struct Ordered<'a> {
    entries: Vec<(Span, &'a Entry)>,
    keys: Vec<(Span, &'a str)>,
}

fn ordered_columns(order: &LogicalOrder) -> BTreeMap<ColumnId<'_>, Ordered<'_>> {
    let mut columns: BTreeMap<ColumnId, Ordered> = BTreeMap::new();
    for e in &order.entries {
        let release = e.release.as_deref().unwrap_or_default();
        let id = [&e.source, &e.table, release, &e.spelling, &e.variable];
        let entry = (span(&e.period), e);
        columns.entry(id).or_default().entries.push(entry);
    }
    for k in &order.row_keys {
        let release = k.release.as_deref().unwrap_or_default();
        for c in &k.columns {
            let id = [&k.source, &k.table, release, &c.spelling, &c.variable];
            let key = (span(&k.period), c.variable_name.as_str());
            columns.entry(id).or_default().keys.push(key);
        }
    }
    columns
}

/// The table of `order`. A row key's type, value set and classification come from its
/// segments, since the order gives only its name. `manifest` is a steward's order file,
/// whose stored type stands where it has one.
pub(crate) fn build(
    order: &LogicalOrder,
    segments: &[Segment],
    manifest: Option<&Manifest>,
) -> Vec<Row> {
    ordered_columns(order)
        .into_iter()
        .flat_map(|(id, ordered)| column_rows(id, &ordered, segments, manifest))
        .collect()
}

/// One column's rows: one for each stretch of days over which its facts are the same.
fn column_rows(
    id: ColumnId,
    ordered: &Ordered,
    segments: &[Segment],
    manifest: Option<&Manifest>,
) -> Vec<Row> {
    let [source, table, release, column, variable] = id;
    let fold = reg_core::fold_identity(column);
    let other_release = |theirs: Option<&str>| {
        !release.is_empty() && theirs.is_some_and(|theirs| theirs != release)
    };
    let segments: Vec<(Span, &Segment)> = segments
        .iter()
        .filter(|s| s.variable == variable && s.table == table)
        .filter(|s| !other_release(s.release.as_deref()))
        .map(|s| (span(&s.period), s))
        .collect();
    let stored: Vec<(Span, &str)> = manifest
        .iter()
        .flat_map(|m| &m.files)
        .flat_map(|f| &f.columns)
        .flat_map(|c| c.refs.iter().map(move |r| (c, r)))
        .filter(|(_, r)| {
            r.source == source
                && r.table == table
                && r.variable.as_deref() == Some(variable)
                && !other_release(r.release.as_deref())
                && reg_core::fold_identity(&r.spelling) == fold
        })
        .filter_map(|(c, r)| Some((span(&r.period), c.storage.dtype.as_deref()?)))
        .collect();
    let spans = (ordered.entries.iter().map(|e| e.0))
        .chain(ordered.keys.iter().map(|k| k.0))
        .chain(segments.iter().map(|s| s.0))
        .chain(stored.iter().map(|s| s.0));
    let mut built: Vec<(Span, Row)> = Vec::new();
    for at in stretches(spans) {
        let entry = ordered.entries.iter().find(|e| holds(e.0, at)).map(|e| e.1);
        let key = ordered.keys.iter().find(|k| holds(k.0, at)).map(|k| k.1);
        let Some(name) = entry.map(|e| e.variable_name.as_str()).or(key) else {
            continue;
        };
        // A steward's parallel files can differ: the row's own column, then its
        // release.
        let segment = segments
            .iter()
            .filter(|s| holds(s.0, at))
            .map(|s| s.1)
            .max_by_key(|s| {
                let own = s.column.as_deref().map(reg_core::fold_identity);
                (own.as_ref() == Some(&fold), s.release.is_some())
            });
        let dtype = stored.iter().find(|s| holds(s.0, at)).map(|s| s.1);
        let dtype = dtype.or_else(|| match entry {
            Some(e) => e.dtype.as_deref(),
            None => segment.and_then(|s| s.dtype.as_deref()),
        });
        let value_set = match entry {
            Some(e) => e.value_set.as_ref(),
            None => segment.and_then(|s| s.value_set.as_ref()),
        };
        let classification = match entry {
            Some(e) => e.classification.as_deref(),
            None => segment.and_then(|s| s.classification.as_deref()),
        };
        let date_form = segment
            .and_then(|s| s.date_encoding)
            .and_then(|e| serde_json::to_value(e).ok()?.as_str().map(str::to_owned));
        let code_spelling = segment.and_then(|s| s.code_spelling);
        let row = Row {
            source: source.to_owned(),
            table: table.to_owned(),
            release: release.to_owned(),
            column: column.to_owned(),
            from: String::new(),
            to: String::new(),
            variable: variable.to_owned(),
            variable_name: name.to_owned(),
            is_key: yes_no(Some(key.is_some())),
            dtype: dtype.unwrap_or_default().to_owned(),
            value_set: value_set.map_or_default(|v| v.hash.clone()),
            classification: classification.unwrap_or_default().to_owned(),
            identifier: yes_no(segment.and_then(|s| s.identifier)),
            sensitive: yes_no(segment.and_then(|s| s.sensitive)),
            date_form: date_form.unwrap_or_default(),
            code_spelling: code_spelling.map_or_default(|c| c.as_str().to_owned()),
        };
        match built.last_mut() {
            Some((last, held)) if last.1 == at.0 && *held == row => last.1 = at.1,
            _ => built.push((at, row)),
        }
    }
    built
        .into_iter()
        .map(|((a, b), mut row)| {
            if (a, b) != ALWAYS {
                row.from = iso(a);
                row.to = iso(b - 1);
            }
            row
        })
        .collect()
}

/// What the answers folder held before a fetch replaces it.
pub(crate) struct Previous {
    /// The order answer's `meta`: the catalog it was asked.
    meta: Option<Value>,
    project: Option<ProjectData>,
    /// The saved table, else one built from a saved logical order; `None` when there is
    /// neither, and so nothing to compare with.
    rows: Option<Vec<Row>>,
    values: BTreeMap<String, Vec<Code>>,
}

impl Previous {
    /// # Errors
    ///
    /// `answer_invalid` for a table that is not as written here.
    pub(crate) fn load(out: &Path) -> Result<Self, Refusal> {
        let json = |name: &str| -> Option<Value> {
            serde_json::from_slice(&std::fs::read(out.join(name)).ok()?).ok()
        };
        // Answers this build cannot read (none yet, another API major) give no labels
        // and no table of their own.
        let answers = load_answers(out).ok();
        let table = out.join(TABLE);
        let rows = if table.exists() {
            let read = csv::Reader::from_path(&table)
                .and_then(|mut r| r.deserialize().collect::<Result<Vec<Row>, _>>());
            Some(read.map_err(|e| {
                Refusal::new(
                    "answer_invalid",
                    table.display().to_string(),
                    format!("not as `reg-mock fetch` wrote it ({e}): delete it and fetch again"),
                )
            })?)
        } else {
            answers.as_ref().and_then(|a| match &a.order {
                Order::Logical(order) => Some(build(order, &a.segments, None)),
                Order::Delivery(_) => None,
            })
        };
        let project =
            json(crate::compile::FETCHED_PROJECT).and_then(|p| reg_core::project::check(&p).ok());
        let order = json("order.json").or_else(|| json("manifest.json"));
        Ok(Self {
            meta: order.and_then(|mut a| a.get_mut("meta").map(Value::take)),
            project,
            rows,
            values: answers.map_or_default(|a| a.values),
        })
    }

    /// The report of what changed from these answers to `rows`, one line a change;
    /// `None` when there is nothing to compare with. The same catalog changes nothing: a
    /// difference there is the project's own edit.
    pub(crate) fn changes<'a>(
        &'a self,
        meta: &Value,
        project: &'a ProjectData,
        rows: &'a [Row],
        values: &BTreeMap<String, Vec<Code>>,
    ) -> Option<Vec<String>> {
        let old = self.rows.as_ref()?;
        let other_catalog = self
            .project
            .as_ref()
            .is_some_and(|p| p.catalog != project.catalog);
        if other_catalog {
            return None;
        }
        if self.same_catalog(meta) {
            return Some(Vec::new());
        }
        // (source, column, release, what) → the days it holds on.
        let mut found: BTreeMap<(&str, &str, &str, String), Vec<Span>> = BTreeMap::new();
        for source in &project.sources {
            let Source::Catalog(now) = source else {
                continue;
            };
            let before = self
                .project
                .as_ref()
                .and_then(|p| catalog_source(p, &now.name));
            // The days both projects ask for: others are the project's own edit.
            let mut asked = asked(now);
            if let Some(before) = before {
                asked = days::overlap(&asked, &self::asked(before));
            }
            let old = of_source(old, &now.name);
            // A new source is the project's own.
            if old.is_empty() {
                continue;
            }
            let new = of_source(rows, &now.name);
            let bounds = old.iter().chain(&new).map(|r| r.0);
            for at in stretches(bounds.chain(asked.iter().copied())) {
                if !asked.iter().any(|&a| holds(a, at)) {
                    continue;
                }
                let (was, is) = (on(&old, at), on(&new, at));
                let mut say = |row: &'a Row, what: String| {
                    found
                        .entry((&now.name, &row.column, &row.release, what))
                        .or_default()
                        .push(at);
                };
                let mut renamed_to = Vec::new();
                for &o in &was {
                    let same = is
                        .iter()
                        .filter(|n| n.key() == o.key())
                        .max_by_key(|n| n.variable == o.variable);
                    // The new column of a variable whose old one is gone: a rename.
                    let renamed = || {
                        is.iter().find(|n| {
                            n.release == o.release
                                && n.variable == o.variable
                                && !was.iter().any(|w| w.key() == n.key())
                        })
                    };
                    if let Some(&n) = same {
                        for what in differences(o, n, &self.values, values) {
                            say(o, what);
                        }
                    } else if let Some(&n) = renamed() {
                        renamed_to.push(n.key());
                        for what in differences(o, n, &self.values, values) {
                            say(o, what);
                        }
                    // Silent only for a column the project itself stopped binding.
                    } else if o.is_key == "yes" || has(&new, o) || binds(now, &o.variable) {
                        say(o, "years gone".to_owned());
                    }
                }
                for &n in &is {
                    let held = was.iter().any(|o| o.key() == n.key());
                    let own_edit = n.is_key != "yes"
                        && !has(&old, n)
                        && before.is_some_and(|b| !binds(b, &n.variable));
                    if !held && !renamed_to.contains(&n.key()) && !own_edit {
                        say(n, "years added".to_owned());
                    }
                }
            }
        }
        Some(
            found
                .into_iter()
                .map(|((source, column, release, what), spans)| {
                    format!("{}: {what}", place(source, column, release, spans))
                })
                .collect(),
        )
    }

    /// The columns of these answers behind a blocked order: those of each binding, or
    /// source, that `paths` (the findings' project paths) name.
    pub(crate) fn blocked<'a>(
        &self,
        project: &ProjectData,
        paths: impl IntoIterator<Item = &'a str>,
    ) -> Vec<Blocked> {
        let mut found: BTreeMap<[String; 5], Vec<Span>> = BTreeMap::new();
        for path in paths {
            let mut parts = path.split('/').skip(1);
            let (Some("sources"), Some(Ok(index))) =
                (parts.next(), parts.next().map(str::parse::<usize>))
            else {
                continue;
            };
            let Some(Source::Catalog(source)) = project.sources.get(index) else {
                continue;
            };
            let variable = match (parts.next(), parts.next().map(str::parse::<usize>)) {
                (Some("bindings"), Some(Ok(b))) => source
                    .catalog_bindings()
                    .find(|(i, _)| *i == b)
                    .map(|(_, binding)| binding.variable.as_str()),
                _ => None,
            };
            let asked = asked(source);
            for row in self.rows.iter().flatten() {
                if row.source != source.name || variable.is_some_and(|v| v != row.variable) {
                    continue;
                }
                let spans = days::overlap(&[row.span()], &asked);
                if !spans.is_empty() {
                    let id = [
                        &row.source,
                        &row.column,
                        &row.release,
                        &row.variable,
                        &row.variable_name,
                    ];
                    found.entry(id.map(Clone::clone)).or_default().extend(spans);
                }
            }
        }
        found
            .into_iter()
            .map(
                |([source, column, release, variable, name], spans)| Blocked {
                    at: place(&source, &column, &release, spans),
                    column,
                    variable,
                    name,
                },
            )
            .collect()
    }

    /// The catalog release these answers came from, for a report's header.
    pub(crate) fn release(&self) -> &str {
        self.meta.as_ref().map_or("unknown", release)
    }

    /// Whether these answers came from the catalog that sends `meta`.
    pub(crate) fn same_catalog(&self, meta: &Value) -> bool {
        self.meta.as_ref() == Some(meta)
    }
}

/// A source's rows, each with its days.
fn of_source<'a>(rows: &'a [Row], name: &str) -> Vec<(Span, &'a Row)> {
    rows.iter()
        .filter(|r| r.source == name)
        .map(|r| (r.span(), r))
        .collect()
}

/// The rows over the whole of `at`.
fn on<'a>(rows: &[(Span, &'a Row)], at: Span) -> Vec<&'a Row> {
    rows.iter()
        .filter(|r| holds(r.0, at))
        .map(|r| r.1)
        .collect()
}

fn has(rows: &[(Span, &Row)], row: &Row) -> bool {
    rows.iter().any(|r| r.1.key() == row.key())
}

/// A column of the last answers that a blocked order no longer delivers as it did.
pub(crate) struct Blocked {
    /// `source.column (years)`.
    pub(crate) at: String,
    pub(crate) column: String,
    pub(crate) variable: String,
    pub(crate) name: String,
}

/// A catalog release by the `meta` of one of its answers.
pub(crate) fn release(meta: &Value) -> &str {
    meta["catalog_version"]
        .as_str()
        .or_else(|| meta["generation"].as_str())
        .unwrap_or("unknown")
}

/// `source.column [release] (years)`.
fn place(source: &str, column: &str, release: &str, spans: Vec<Span>) -> String {
    let release = match release {
        "" => String::new(),
        name => format!(" [{name}]"),
    };
    let days: Vec<(String, String)> = days::merge(spans)
        .into_iter()
        .filter(|&span| span != ALWAYS)
        .map(|(a, b)| (iso(a), iso(b - 1)))
        .collect();
    let years = match days.as_slice() {
        [] => String::new(),
        days => format!(" ({})", reg_core::render(days)),
    };
    format!("{source}.{column}{release}{years}")
}

fn catalog_source<'a>(project: &'a ProjectData, name: &str) -> Option<&'a CatalogSource> {
    project
        .sources
        .iter()
        .filter_map(Source::catalog)
        .find(|s| s.name == name)
}

fn asked(source: &CatalogSource) -> Vec<Span> {
    let Some(intervals) = source.period.intervals() else {
        return vec![ALWAYS];
    };
    intervals
        .into_iter()
        .map(|(first, last)| {
            span(&Period {
                start: Some(first),
                end: Some(reg_core::next_iso_day(&last)),
            })
        })
        .collect()
}

fn binds(source: &CatalogSource, variable: &str) -> bool {
    source
        .catalog_bindings()
        .any(|(_, b)| b.variable == variable)
}

/// What differs between two rows of the same column on the same days.
fn differences(
    old: &Row,
    new: &Row,
    old_values: &BTreeMap<String, Vec<Code>>,
    new_values: &BTreeMap<String, Vec<Code>>,
) -> Vec<String> {
    let shown = |s: &str| if s.is_empty() { "none" } else { s }.to_owned();
    let mut found = Vec::new();
    if old.column != new.column {
        found.push(format!("column renamed to {}", new.column));
    }
    if old.variable != new.variable {
        found.push(format!(
            "now under another variable: {} {:?} -> {} {:?}",
            old.variable, old.variable_name, new.variable, new.variable_name
        ));
    } else if old.variable_name != new.variable_name {
        found.push(format!(
            "variable name: {:?} -> {:?}",
            old.variable_name, new.variable_name
        ));
    }
    for (what, a, b) in [
        ("type", &old.dtype, &new.dtype),
        ("date form", &old.date_form, &new.date_form),
        ("code spelling", &old.code_spelling, &new.code_spelling),
        ("classification", &old.classification, &new.classification),
    ] {
        if a != b {
            found.push(format!("{what}: {} -> {}", shown(a), shown(b)));
        }
    }
    // An unstated mark and a `no` ask nothing of the project, so only a `yes` tells.
    for (what, a, b) in [
        ("identifier mark", &old.identifier, &new.identifier),
        ("sensitive mark", &old.sensitive, &new.sensitive),
    ] {
        match (a == "yes", b == "yes") {
            (false, true) => found.push(format!("{what} added")),
            (true, false) => found.push(format!("{what} removed")),
            _ => {}
        }
    }
    if old.value_set != new.value_set {
        let codes = match (old.value_set.as_str(), new.value_set.as_str()) {
            ("", _) => Some("code list added".to_owned()),
            (_, "") => Some("code list removed".to_owned()),
            (a, b) => match (old_values.get(a), new_values.get(b)) {
                (Some(a), Some(b)) => code_changes(a, b),
                _ => Some("code list changed (one of the lists is not saved)".to_owned()),
            },
        };
        found.extend(codes);
    }
    found
}

/// `None` when the two lists hold the same codes with the same labels.
fn code_changes(old: &[Code], new: &[Code]) -> Option<String> {
    let by_code = |codes: &'_ [Code]| -> BTreeMap<String, String> {
        codes
            .iter()
            .map(|c| (c.code.clone(), c.label.clone().unwrap_or_default()))
            .collect()
    };
    let (old, new) = (by_code(old), by_code(new));
    let only = |a: &BTreeMap<String, String>, b: &BTreeMap<String, String>| -> Vec<String> {
        a.iter()
            .filter(|(code, _)| !b.contains_key(*code))
            .map(|(code, label)| format!("{code} {label:?}"))
            .collect()
    };
    let relabelled: Vec<String> = old
        .iter()
        .filter_map(|(code, label)| {
            let now = new.get(code).filter(|now| *now != label)?;
            Some(format!("{code} {label:?} -> {now:?}"))
        })
        .collect();
    let said: Vec<String> = [
        ("added", only(&new, &old)),
        ("removed", only(&old, &new)),
        ("relabelled", relabelled),
    ]
    .into_iter()
    .filter(|(_, codes)| !codes.is_empty())
    .map(|(what, codes)| format!("{what} {}", codes.join(", ")))
    .collect();
    (!said.is_empty()).then(|| format!("codes {}", said.join("; ")))
}

pub(crate) fn write(out: &Path, rows: &[Row]) -> Result<(), Refusal> {
    let path = out.join(TABLE);
    let written = csv::Writer::from_path(&path).and_then(|mut w| {
        for row in rows {
            w.serialize(row)?;
        }
        Ok(w.flush()?)
    });
    written.map_err(|e| Refusal::new("io", path.display().to_string(), e.to_string()))
}

/// Write the report, only when there is something to say: a later fetch that finds
/// nothing leaves the last one.
pub(crate) fn write_changes(out: &Path, header: &str, lines: &[String]) -> Result<(), Refusal> {
    if lines.is_empty() {
        return Ok(());
    }
    let path = out.join(CHANGES);
    let text = format!("{header}\n\n{}\n", lines.join("\n"));
    std::fs::write(&path, text).map_err(|e| Refusal::io(&path, &e))
}
