//! The order table (DESIGN.md, "Fetch"): one row per ordered column and stretch of days,
//! kept beside the saved answers, and what a catalog release changed in it.

use std::collections::BTreeMap;
use std::path::Path;

use reg_core::days::{self, Span};
use reg_core::issue::iso_day;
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
#[serde(deny_unknown_fields)]
pub(crate) struct Row {
    source: String,
    table: String,
    release: String,
    column: String,
    /// The first and last day, blank for an open end.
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
        let day = reg_core::iso_day_number;
        (
            day(&self.from).unwrap_or(ALWAYS.0),
            day(&self.to).map_or(ALWAYS.1, |d| d + 1),
        )
    }

    /// One column of one release; the catalog may change only a name's letter case.
    fn key(&self) -> (&str, String) {
        (&self.release, reg_core::fold_identity(&self.column))
    }
}

/// The first and last day of `span`, blank for an open end.
fn bounds((a, b): Span) -> (String, String) {
    let first = if a == ALWAYS.0 {
        String::new()
    } else {
        iso_day(a)
    };
    let last = if b == ALWAYS.1 {
        String::new()
    } else {
        iso_day(b - 1)
    };
    (first, last)
}

fn holds(span: Span, (a, b): Span) -> bool {
    span.0 <= a && b <= span.1
}

fn yes_no(flag: Option<bool>) -> String {
    flag.map_or("", |f| if f { "yes" } else { "no" }).to_owned()
}

/// What the order says of one column: its entries, and its row-key stretches with the
/// variable's name.
type Ordered<'a> = (Vec<(Span, &'a Entry)>, Vec<(Span, &'a str)>);

/// The table of `order`. A row key's type, value set and classification come from its
/// segments, since the order gives only its name. `manifest` is a steward's order file,
/// whose stored type stands where it has one.
pub(crate) fn build(
    order: &LogicalOrder,
    segments: &[Segment],
    manifest: Option<&Manifest>,
) -> Vec<Row> {
    // (source, table, release, column, variable).
    let mut columns: BTreeMap<[&str; 5], Ordered> = BTreeMap::new();
    for e in &order.entries {
        let release = e.release.as_deref().unwrap_or_default();
        let id = [&e.source, &e.table, release, &e.spelling, &e.variable];
        let entry = (e.period.days(ALWAYS), e);
        columns.entry(id).or_default().0.push(entry);
    }
    for k in &order.row_keys {
        let release = k.release.as_deref().unwrap_or_default();
        for c in &k.columns {
            let id = [&k.source, &k.table, release, &c.spelling, &c.variable];
            let key = (k.period.days(ALWAYS), c.variable_name.as_str());
            columns.entry(id).or_default().1.push(key);
        }
    }
    columns
        .into_iter()
        .flat_map(|(id, ordered)| column_rows(id, &ordered, segments, manifest))
        .collect()
}

/// One column's rows: one for each stretch of days over which its facts are the same.
fn column_rows(
    [source, table, release, column, variable]: [&str; 5],
    (entries, keys): &Ordered,
    segments: &[Segment],
    manifest: Option<&Manifest>,
) -> Vec<Row> {
    let fold = reg_core::fold_identity(column);
    let named = |name: &str| reg_core::fold_identity(name) == fold;
    let other_release = |theirs: Option<&str>| {
        !release.is_empty() && theirs.is_some_and(|theirs| theirs != release)
    };
    // Other tables' too: a row key carried from one has no segment on this one.
    let segments: Vec<(Span, &Segment)> = segments
        .iter()
        .filter(|s| s.variable == variable)
        .filter(|s| s.table != table || !other_release(s.release.as_deref()))
        .map(|s| (s.period.days(ALWAYS), s))
        .collect();
    // The order names a steward's column as its files do, or (a slot family) as the
    // catalog does: the files' name first.
    let mut stored: Vec<(bool, Span, &str)> = manifest
        .iter()
        .flat_map(|m| &m.files)
        .flat_map(|f| &f.columns)
        .flat_map(|c| c.refs.iter().map(move |r| (c, r)))
        .filter(|(c, r)| {
            r.source == source
                && r.table == table
                && r.variable.as_deref() == Some(variable)
                && !other_release(r.release.as_deref())
                && (named(&c.name) || named(&r.spelling))
        })
        .filter_map(|(c, r)| {
            let dtype = c.storage.dtype.as_deref()?;
            Some((!named(&c.name), r.period.days(ALWAYS), dtype))
        })
        .collect();
    stored.sort_by_key(|s| s.0);
    let spans = (entries.iter().map(|e| e.0))
        .chain(keys.iter().map(|k| k.0))
        .chain(segments.iter().map(|s| s.0))
        .chain(stored.iter().map(|s| s.1));
    let mut built: Vec<(Span, Row)> = Vec::new();
    for at in days::slices(spans) {
        let entry = entries.iter().find(|e| holds(e.0, at)).map(|e| e.1);
        let key = keys.iter().find(|k| holds(k.0, at)).map(|k| k.1);
        let Some(name) = entry.map(|e| e.variable_name.as_str()).or(key) else {
            continue;
        };
        // This table's (as `compile`, another's only for a column that is no binding), a
        // steward's parallel files by the row's own column, then by release.
        let segment = segments
            .iter()
            .filter(|s| holds(s.0, at) && (s.1.table == table || entry.is_none()))
            .map(|s| s.1)
            .max_by_key(|s| {
                let own = s.column.as_deref().is_some_and(named);
                (s.table == table, own, s.release.is_some())
            });
        let (dtype, value_set, classification) = match entry {
            Some(e) => (
                e.dtype.as_deref(),
                e.value_set.as_ref(),
                e.classification.as_deref(),
            ),
            None => (
                segment.and_then(|s| s.dtype.as_deref()),
                segment.and_then(|s| s.value_set.as_ref()),
                segment.and_then(|s| s.classification.as_deref()),
            ),
        };
        let dtype = stored
            .iter()
            .find(|s| holds(s.1, at))
            .map(|s| s.2)
            .or(dtype);
        let date_form = segment
            .and_then(|s| s.date_encoding)
            .and_then(|e| serde_json::to_value(e).ok()?.as_str().map(str::to_owned));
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
            code_spelling: segment
                .and_then(|s| s.code_spelling)
                .map_or_default(|c| c.as_str().to_owned()),
        };
        match built.last_mut() {
            Some((last, held)) if last.1 == at.0 && *held == row => last.1 = at.1,
            _ => built.push((at, row)),
        }
    }
    built
        .into_iter()
        .map(|(span, mut row)| {
            (row.from, row.to) = bounds(span);
            row
        })
        .collect()
}

/// What the answers folder held before a fetch replaces it.
pub(crate) struct Previous {
    /// The `meta` of the catalog the rows came from.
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
        // The table names its own catalog: an interrupted fetch can leave newer answers
        // beside it.
        let (meta, rows) = if table.exists() {
            let (meta, rows) = read(&table).map_err(|e| {
                Refusal::new(
                    "answer_invalid",
                    table.display().to_string(),
                    format!(
                        "not as `reg-mock fetch` wrote it ({e}): restore the committed file, \
                         or delete it and fetch again"
                    ),
                )
            })?;
            (Some(meta), Some(rows))
        } else {
            let order = json("order.json").or_else(|| json("manifest.json"));
            let rows = answers.as_ref().and_then(|a| match &a.order {
                Order::Logical(order) => Some(build(order, &a.segments, None)),
                Order::Delivery(_) => None,
            });
            (
                order.and_then(|mut a| a.get_mut("meta").map(Value::take)),
                rows,
            )
        };
        Ok(Self {
            meta,
            project: json(crate::compile::FETCHED_PROJECT)
                .and_then(|p| reg_core::project::check(&p).ok()),
            rows,
            values: answers.map_or_default(|a| a.values),
        })
    }

    /// Write the table of the saved answers where there is none yet, before they are
    /// replaced.
    pub(crate) fn keep(&self, out: &Path) -> Result<(), Refusal> {
        match (&self.meta, &self.rows) {
            (Some(meta), Some(rows)) if !out.join(TABLE).exists() => write(out, meta, rows),
            _ => Ok(()),
        }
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
        for now in project.sources.iter().filter_map(Source::catalog) {
            let before = self
                .project
                .iter()
                .flat_map(|p| &p.sources)
                .filter_map(Source::catalog)
                .find(|s| s.name == now.name);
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
            let binds = |source: &CatalogSource, variable: &str| {
                source
                    .catalog_bindings()
                    .any(|(_, b)| b.variable == variable)
            };
            let has =
                |rows: &[(Span, &Row)], row: &Row| rows.iter().any(|r| r.1.key() == row.key());
            let ends = old.iter().chain(&new).map(|r| r.0);
            for at in days::slices(ends.chain(asked.iter().copied())) {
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
                // The keys of `is` that a row of `was` was compared with.
                let mut met = Vec::new();
                for &o in &was {
                    let same = is
                        .iter()
                        .filter(|n| n.key() == o.key())
                        .max_by_key(|n| n.variable == o.variable);
                    // Else the new column of its variable: a rename.
                    let renamed = || {
                        is.iter().find(|n| {
                            n.release == o.release
                                && n.variable == o.variable
                                && !was.iter().any(|w| w.key() == n.key())
                        })
                    };
                    if let Some(&n) = same.or_else(renamed) {
                        met.push(n.key());
                        for what in differences(o, n, &self.values, values) {
                            say(o, what);
                        }
                    // Silent only for a column the project itself stopped binding.
                    } else if o.is_key == "yes" || has(&new, o) || binds(now, &o.variable) {
                        say(o, "years gone".to_owned());
                    }
                }
                for &n in &is {
                    let own_edit = n.is_key != "yes"
                        && !has(&old, n)
                        && before.is_some_and(|b| !binds(b, &n.variable));
                    if !met.contains(&n.key()) && !own_edit {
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

    /// The columns of these answers behind a blocked order, by register: those of each
    /// binding, or source, that `paths` (the findings' project paths) name.
    pub(crate) fn blocked<'a>(
        &self,
        project: &ProjectData,
        paths: impl IntoIterator<Item = &'a str>,
    ) -> BTreeMap<String, Vec<Blocked>> {
        let mut found: BTreeMap<[&str; 5], Vec<Span>> = BTreeMap::new();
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
            let variable = match (parts.next(), parts.next()) {
                (Some("bindings"), Some(b)) => {
                    let binding = b.parse().ok();
                    match binding.and_then(|b| project.catalog_binding(index, b)) {
                        Some(binding) => Some(&binding.variable),
                        // A column entered by hand: the catalog has none of it.
                        None => continue,
                    }
                }
                _ => None,
            };
            let asked = asked(source);
            for row in self.rows.iter().flatten() {
                if row.source != source.name || variable.is_some_and(|v| *v != row.variable) {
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
                    found
                        .entry(id.map(String::as_str))
                        .or_default()
                        .extend(spans);
                }
            }
        }
        let mut registers: BTreeMap<String, Vec<Blocked>> = BTreeMap::new();
        for ([source, column, release, variable, name], spans) in found {
            let register = variable.rsplit_once('/').map_or("", |v| v.0);
            registers
                .entry(register.to_owned())
                .or_default()
                .push(Blocked {
                    at: place(source, column, release, spans),
                    column: column.to_owned(),
                    variable: variable.to_owned(),
                    name: name.to_owned(),
                });
        }
        registers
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
        .map(bounds)
        .collect();
    let years = match days.as_slice() {
        [] => String::new(),
        days => format!(" ({})", reg_core::render(days)),
    };
    format!("{source}.{column}{release}{years}")
}

fn asked(source: &CatalogSource) -> Vec<Span> {
    let day = |iso: &str| reg_core::iso_day_number(iso).expect("an ISO day");
    source.period.intervals().map_or_else(
        || vec![ALWAYS],
        |intervals| {
            intervals
                .iter()
                .map(|(first, last)| (day(first), day(last) + 1))
                .collect()
        },
    )
}

/// What differs between two rows of the same column on the same days.
fn differences(
    old: &Row,
    new: &Row,
    old_values: &BTreeMap<String, Vec<Code>>,
    new_values: &BTreeMap<String, Vec<Code>>,
) -> Vec<String> {
    fn shown(s: &str) -> &str {
        if s.is_empty() { "none" } else { s }
    }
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
    fn by_code(codes: &[Code]) -> BTreeMap<&str, &str> {
        codes
            .iter()
            .map(|c| (c.code.as_str(), c.label.as_deref().unwrap_or_default()))
            .collect()
    }
    let (old, new) = (by_code(old), by_code(new));
    let only = |a: &BTreeMap<&str, &str>, b: &BTreeMap<&str, &str>| -> Vec<String> {
        a.iter()
            .filter(|(code, _)| !b.contains_key(*code))
            .map(|(code, label)| format!("{code} {label:?}"))
            .collect()
    };
    let relabelled = old.iter().filter_map(|(code, label)| {
        let now = new.get(code).filter(|now| *now != label)?;
        Some(format!("{code} {label:?} -> {now:?}"))
    });
    let said: Vec<String> = [
        ("added", only(&new, &old)),
        ("removed", only(&old, &new)),
        ("relabelled", relabelled.collect()),
    ]
    .into_iter()
    .filter(|(_, codes)| !codes.is_empty())
    .map(|(what, codes)| format!("{what} {}", codes.join(", ")))
    .collect();
    (!said.is_empty()).then(|| format!("codes {}", said.join("; ")))
}

/// A saved table: its first line's `meta`, and its rows.
fn read(table: &Path) -> Result<(Value, Vec<Row>), String> {
    let text = std::fs::read_to_string(table).map_err(|e| e.to_string())?;
    let (head, body) = text.split_once('\n').unwrap_or((&text, ""));
    let meta = head
        .strip_prefix("# ")
        .and_then(|meta| serde_json::from_str(meta).ok())
        .filter(Value::is_object)
        .ok_or("no first line naming its catalog")?;
    let rows: Vec<Row> = csv::Reader::from_reader(body.as_bytes())
        .deserialize()
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    for day in rows.iter().flat_map(|r| [&r.from, &r.to]) {
        if !day.is_empty() && reg_core::iso_day_number(day).is_none() {
            return Err(format!("{day:?} is not a day (YYYY-MM-DD)"));
        }
    }
    Ok((meta, rows))
}

/// Replaced whole or not at all: it is what the next fetch compares with.
pub(crate) fn write(out: &Path, meta: &Value, rows: &[Row]) -> Result<(), Refusal> {
    let path = out.join(TABLE);
    let temp = path.with_extension("csv.tmp");
    let failed = |e: String| Refusal::new("io", path.display().to_string(), e);
    let mut csv = csv::Writer::from_writer(format!("# {meta}\n").into_bytes());
    for row in rows {
        csv.serialize(row).map_err(|e| failed(e.to_string()))?;
    }
    let text = csv.into_inner().map_err(|e| failed(e.to_string()))?;
    std::fs::write(&temp, text)
        .and_then(|()| std::fs::rename(&temp, &path))
        .map_err(|e| {
            // `out` is committed.
            let _ = std::fs::remove_file(&temp);
            failed(e.to_string())
        })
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
