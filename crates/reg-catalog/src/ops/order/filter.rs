//! The order check of a binding's code filter (crates/DESIGN.md, "Row filters by code"):
//! the variable must be coded and not an identifier, its type must hold the entries, and
//! each entry must name a code of the value sets and classifications its served pieces
//! carry, in either spelling where a classification writes it with a mark. Where one of
//! those classifications is stated to hold current codes only, an entry none has is
//! warned of instead. An entry whose
//! other spelling the filter leaves out is warned of; a variable stated `undotted` has one
//! spelling, and a dotted entry is refused. The structural layer has already checked the
//! filter's shape.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use reg_core::IssueLevel;
use reg_core::manifest::CodeFilter;
use reg_core::project::CatalogBinding;
use rusqlite::Connection;

use super::Issue;
use super::window::Coding;
use crate::Error;

/// What a classification writes inside a code and a delivery may leave out: ICD-10's dot
/// and ICD-8's comma.
const MARKS: [char; 2] = ['.', ','];

/// The findings of `binding`'s filter over `coding`, the facts of every piece it is
/// served from. None without a filter or a served piece.
pub(super) fn check(
    conn: &Connection,
    composed: bool,
    (source, s, b): (&str, usize, usize),
    binding: &CatalogBinding,
    coding: &[Coding],
) -> Result<Vec<Issue>, Error> {
    let Some(filter) = &binding.filter else {
        return Ok(Vec::new());
    };
    if coding.is_empty() {
        return Ok(Vec::new());
    }
    let base = format!("/sources/{s}/bindings/{b}/filter");
    let issue = |level, code: &str, path: String, message: String| Issue {
        source: Some(source.to_owned()),
        variable: Some(binding.variable.clone()),
        ..Issue::new(level, code, path, message)
    };
    let variable = &binding.variable;
    if coding.iter().any(|c| c.coded == "no" || c.identifier) {
        return Ok(vec![issue(
            IssueLevel::Error,
            "filter_variable_not_coded",
            base,
            format!(
                "{variable} is not a coded variable, so its rows cannot be selected by code. \
                 Remove the filter."
            ),
        )]);
    }
    let types: BTreeSet<&str> = coding.iter().filter_map(|c| c.dtype.as_deref()).collect();
    if let Some(other) = types.iter().find(|t| !matches!(**t, "text" | "integer")) {
        return Ok(vec![issue(
            IssueLevel::Error,
            "filter_type",
            base,
            format!(
                "{variable} is {other}, and only text and integer variables can be selected \
                 by code. Remove the filter."
            ),
        )]);
    }
    let mut found = Vec::new();
    if types.contains("integer") {
        if !filter.prefixes.is_empty() {
            found.push(issue(
                IssueLevel::Error,
                "filter_type",
                format!("{base}/prefixes"),
                format!(
                    "{variable} is an integer, which is selected by exact codes only. \
                     List the codes instead of prefixes."
                ),
            ));
        }
        for (k, code) in filter.codes.iter().enumerate() {
            if !CodeFilter::integer_code(code) {
                found.push(issue(
                    IssueLevel::Error,
                    "filter_type",
                    format!("{base}/codes/{k}"),
                    format!("{variable} is an integer, and {code:?} is not a whole number of at most 18 digits."),
                ));
            }
        }
    }
    let (mut listed, mut classified) = known(conn, composed, coding)?;
    let current = current_only(conn, composed, coding)?;
    // Refused only where every served piece says so: a successor may not.
    let undotted = coding.iter().all(|c| c.undotted);
    if undotted {
        for codes in [&mut listed, &mut classified] {
            *codes = codes.iter().map(|c| c.replace('.', "")).collect();
        }
    }
    if listed.is_empty() {
        found.push(issue(
            IssueLevel::Warning,
            "filter_codes_unchecked",
            base.clone(),
            format!(
                "{variable} has no documented code list here, so the filter's codes are \
                 passed on unchecked."
            ),
        ));
    }
    // An integer column holds numbers, which have one spelling.
    found.extend(entries(
        &Lists::new(filter, &listed, &classified, &current),
        variable,
        &base,
        !types.contains("integer"),
        undotted,
        issue,
    ));
    Ok(found)
}

/// The findings of each entry: dotted where the variable is written without dots, unknown
/// to the lists (warned of where one holds current codes only), or with another spelling
/// the filter leaves out, which only `text` has.
fn entries(
    lists: &Lists,
    variable: &str,
    base: &str,
    text: bool,
    undotted: bool,
    issue: impl Fn(IssueLevel, &str, String, String) -> Issue,
) -> Vec<Issue> {
    let mut found = Vec::new();
    let dotted = |entry: &str, path: &str| {
        (undotted && entry.contains('.')).then(|| {
            issue(
                IssueLevel::Error,
                "filter_code_spelling",
                path.to_owned(),
                format!(
                    "{variable} is written without dots: write {:?}, not {entry:?}.",
                    entry.replace('.', "")
                ),
            )
        })
    };
    for (k, code) in lists.filter.codes.iter().enumerate() {
        let path = format!("{base}/codes/{k}");
        if let Some(refusal) = dotted(code, &path) {
            found.push(refusal);
            continue;
        }
        match lists.code(code) {
            Err(Unlisted) if !lists.current.is_empty() => found.extend(retired(
                lists,
                variable,
                (code, false),
                &path,
                text,
                undotted,
                &issue,
            )),
            Err(Unlisted) => found.push(issue(
                IssueLevel::Error,
                "filter_code_unknown",
                path,
                format!(
                    "{code:?} is not a code of {variable} in the requested period. Check the \
                     codes with the values tool."
                ),
            )),
            Ok(Some(other)) if text => found.push(issue(
                IssueLevel::Warning,
                "filter_spelling_unstated",
                path,
                unstated(variable, code, &other, false),
            )),
            Ok(_) => {}
        }
    }
    for (k, prefix) in lists.filter.prefixes.iter().enumerate() {
        let path = format!("{base}/prefixes/{k}");
        if let Some(refusal) = dotted(prefix, &path) {
            found.push(refusal);
            continue;
        }
        match lists.prefix(prefix) {
            Err(Unlisted) if !lists.current.is_empty() => found.extend(retired(
                lists,
                variable,
                (prefix, true),
                &path,
                text,
                undotted,
                &issue,
            )),
            Err(Unlisted) => found.push(issue(
                IssueLevel::Error,
                "filter_prefix_unknown",
                path,
                format!(
                    "No code of {variable} in the requested period starts with {prefix:?}. \
                     Check the codes with the values tool."
                ),
            )),
            Ok(Some(other)) if text => found.push(issue(
                IssueLevel::Warning,
                "filter_spelling_unstated",
                path,
                unstated(variable, prefix, &other, true),
            )),
            Ok(_) => {}
        }
    }
    found
}

/// The warnings of an entry no list has, where a list holds current codes only and so may
/// have retired it. It is matched as written, so with a mark it also gets the spelling the
/// filter leaves out, as on a column with no list.
fn retired(
    lists: &Lists,
    variable: &str,
    (entry, is_prefix): (&str, bool),
    path: &str,
    text: bool,
    undotted: bool,
    issue: &impl Fn(IssueLevel, &str, String, String) -> Issue,
) -> Vec<Issue> {
    let names: Vec<&str> = lists.current.iter().map(String::as_str).collect();
    let holds = if names.len() == 1 { "holds" } else { "hold" };
    let names = names.join(" and ");
    let mut message = if is_prefix {
        format!(
            "No code list of {variable} in the requested period has a code starting with \
             {entry:?}, but {names} {holds} only current codes, so there may be retired codes \
             under it. The prefix is passed on unchecked."
        )
    } else {
        format!(
            "{entry:?} is in no code list of {variable} in the requested period, but {names} \
             {holds} only current codes, so it may be a retired code. It is passed on \
             unchecked."
        )
    };
    let marked = entry.contains(MARKS);
    // Where the dot goes is not known for a code no list has: advised where a listed code
    // has a mark within the entry's length, unless the filter has a dotted spelling of it.
    let splits = (lists.marked.values().flatten())
        .any(|code| code.find(MARKS).is_some_and(|at| at < entry.len()));
    let spelled = (lists.filter.codes.iter().chain(&lists.filter.prefixes))
        .any(|other| other.contains(MARKS) && other.replace(MARKS, "") == entry);
    if text && !undotted && !marked && splits && !spelled {
        message.push_str(" If it is also written with a dot or comma, list that spelling too.");
    }
    let mut found = vec![issue(
        IssueLevel::Warning,
        "filter_code_unlisted",
        path.to_owned(),
        message,
    )];
    let other = entry.replace(MARKS, "");
    let left_out = if is_prefix {
        !lists.covers(&other)
    } else {
        !lists.selects.admits(&other, false)
    };
    if text && marked && !other.is_empty() && left_out {
        found.push(issue(
            IssueLevel::Warning,
            "filter_spelling_unstated",
            path.to_owned(),
            unstated(variable, entry, &other, is_prefix),
        ));
    }
    found
}

/// The message of an entry whose other spelling `other` the filter leaves out.
fn unstated(variable: &str, entry: &str, other: &str, is_prefix: bool) -> String {
    // A mark that only ends a prefix: without it, the prefix selects both.
    let remedy = if is_prefix && entry.starts_with(other) {
        format!("Write {other:?}, which selects both.")
    } else {
        format!("{entry:?} does not select {other:?}. List both.")
    };
    format!(
        "Whether the delivery writes the codes of {variable} with punctuation is not stated, \
         and the filter matches exactly. {remedy}"
    )
}

/// An entry that names no listed code in either spelling.
struct Unlisted;

/// What a filter's entries are checked against. Empty lists check nothing.
struct Lists<'a> {
    filter: &'a reg_core::project::CodeFilter,
    /// What the runner keeps of a text value; the check knows no physical column.
    selects: CodeFilter,
    listed: &'a BTreeSet<String>,
    classified: &'a BTreeSet<String>,
    /// The classification codes written with a mark, by how they read without one.
    marked: BTreeMap<String, Vec<&'a str>>,
    /// The selected class versions that hold current codes only.
    current: &'a BTreeSet<String>,
}

impl<'a> Lists<'a> {
    fn new(
        filter: &'a reg_core::project::CodeFilter,
        listed: &'a BTreeSet<String>,
        classified: &'a BTreeSet<String>,
        current: &'a BTreeSet<String>,
    ) -> Self {
        let mut marked: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for code in classified.iter().filter(|c| c.contains(MARKS)) {
            marked
                .entry(code.replace(MARKS, ""))
                .or_default()
                .push(code);
        }
        Self {
            filter,
            selects: CodeFilter::new(
                "",
                filter.codes.iter().map(String::as_str),
                filter.prefixes.iter().map(String::as_str),
            ),
            listed,
            classified,
            marked,
            current,
        }
    }

    /// The other spelling of the exact code `code` when the filter does not select it.
    fn code(&self, code: &str) -> Result<Option<String>, Unlisted> {
        let listed = self.listed.contains(code);
        if !self.listed.is_empty() && !listed && !self.marked.contains_key(code) {
            return Err(Unlisted);
        }
        Ok(if code.contains(MARKS) {
            // On a value set alone, a mark is part of the code.
            (self.listed.is_empty() || self.classified.contains(code))
                .then(|| code.replace(MARKS, ""))
                .filter(|o| !o.is_empty() && !self.selects.admits(o, false))
        } else {
            self.marked
                .get(code)
                .into_iter()
                .flatten()
                .find(|c| !self.selects.admits(c, false))
                .map(|&c| c.to_owned())
        })
    }

    /// Whether a prefix of the filter covers the longer codes `spelling` starts; an exact
    /// code does not.
    fn covers(&self, spelling: &str) -> bool {
        self.filter
            .prefixes
            .iter()
            .any(|p| spelling.starts_with(p.as_str()))
    }

    /// A spelling of `prefix`, or of a code it names, that the filter does not select.
    fn prefix(&self, prefix: &str) -> Result<Option<String>, Unlisted> {
        // The classification codes `prefix` names when their marks are left out.
        let mut unmarked = self
            .marked
            .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
            .take_while(|(read, _)| read.starts_with(prefix))
            .flat_map(|(_, codes)| codes.iter().copied())
            .peekable();
        if !self.listed.is_empty() && !starts_some(self.listed, prefix) && unmarked.peek().is_none()
        {
            return Err(Unlisted);
        }
        if prefix.contains(MARKS) {
            let other = prefix.replace(MARKS, "");
            let coded = self.listed.is_empty() || starts_some(self.classified, prefix);
            return Ok((coded && !other.is_empty() && !self.covers(&other)).then_some(other));
        }
        Ok(unmarked
            .filter(|c| !c.starts_with(prefix))
            .map(|c| leading(c, prefix.len()))
            .find(|spelling| !self.covers(spelling)))
    }
}

/// The start of `code` that holds `n` characters besides its marks.
fn leading(code: &str, n: usize) -> String {
    let mut left = n;
    code.chars()
        .take_while(|c| {
            let take = left > 0;
            if !MARKS.contains(c) {
                left = left.saturating_sub(1);
            }
            take
        })
        .collect()
}

/// Whether a code starts with `prefix`: the first code at or after it does, if any does.
fn starts_some(codes: &BTreeSet<String>, prefix: &str) -> bool {
    codes
        .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
        .next()
        .is_some_and(|c| c.starts_with(prefix))
}

/// The pieces' class versions stated to hold current codes only, in the base and, in the
/// composed view, the holdings database.
fn current_only(
    conn: &Connection,
    composed: bool,
    coding: &[Coding],
) -> Result<BTreeSet<String>, Error> {
    let versions = coding.iter().filter_map(|c| c.class_version.as_deref());
    let mut current = BTreeSet::new();
    for db in databases(composed) {
        let mut stmt = conn.prepare(&format!(
            "SELECT EXISTS (SELECT 1 FROM {db}.class_version \
             WHERE pid = ?1 AND current_codes_only)"
        ))?;
        for version in versions.clone() {
            if stmt.query_row([version], |row| row.get(0))? {
                current.insert(version.to_owned());
            }
        }
    }
    Ok(current)
}

/// The base and, in the composed view, the holdings database.
fn databases(composed: bool) -> &'static [&'static str] {
    if composed {
        &["main", "held"]
    } else {
        &["main"]
    }
}

/// Every code of the pieces' value sets and class versions, and those of the class
/// versions alone, read by public identity (hash, class version id) in the base and, in the
/// composed view, the holdings database.
fn known(
    conn: &Connection,
    composed: bool,
    coding: &[Coding],
) -> Result<(BTreeSet<String>, BTreeSet<String>), Error> {
    let hashes: BTreeSet<&str> = coding
        .iter()
        .filter_map(|c| c.valueset.as_deref())
        .collect();
    let versions: BTreeSet<&str> = coding
        .iter()
        .filter_map(|c| c.class_version.as_deref())
        .collect();
    let mut listed = BTreeSet::new();
    let mut classified = BTreeSet::new();
    for db in databases(composed) {
        for (keys, codes, sql) in [
            (
                &hashes,
                &mut listed,
                format!(
                    "SELECT t.body FROM {db}.valueset v JOIN {db}.vs_item i ON i.valueset_id = v.id \
                     JOIN {db}.text t ON t.id = i.code_text WHERE v.hash = ?1"
                ),
            ),
            (
                &versions,
                &mut classified,
                format!(
                    "SELECT t.body FROM {db}.class_version cv \
                     JOIN {db}.vs_item i ON i.valueset_id = cv.valueset_id \
                     JOIN {db}.text t ON t.id = i.code_text WHERE cv.pid = ?1"
                ),
            ),
        ] {
            let mut stmt = conn.prepare(&sql)?;
            for key in keys {
                for code in stmt.query_map([key], |row| row.get::<_, String>(0))? {
                    codes.insert(code?);
                }
            }
        }
    }
    listed.extend(classified.iter().cloned());
    Ok((listed, classified))
}
