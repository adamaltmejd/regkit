//! The saved catalog answers `compile` reads: HTTP API response documents (`{data,
//! meta}`) saved verbatim by `fetch`. Only the fields compile uses are read, and unknown
//! fields are ignored, since these are another contract's documents
//! (conformance/api/operations.toml), not this crate's; [`check_api`] refuses another
//! API major's, whose fields could be dropped unread.

use std::cmp::Ordering;

use reg_core::issue::Period;
use reg_core::manifest::{CodeSpelling, Encoding};
use reg_core::{API_VERSION, SpecialValue};
use serde::Deserialize;

use crate::Refusal;

#[derive(Deserialize)]
pub struct Envelope<T> {
    pub data: T,
    pub meta: Meta,
}

#[derive(Deserialize)]
pub struct Meta {
    pub api_version: String,
    pub generation: String,
}

/// Refuse an answer of another API major than this build's, saying which side to update.
/// `older_server` is what to do when the answer's is the lower one.
///
/// # Errors
///
/// `api_version` at `at`.
pub(crate) fn check_api(theirs: &str, at: &str, older_server: &str) -> Result<(), Refusal> {
    let major = |v: &str| v.split('.').next().and_then(|m| m.parse::<u32>().ok());
    let remedy = match major(theirs).cmp(&major(API_VERSION)) {
        Ordering::Equal => return Ok(()),
        Ordering::Less => format!("The answer is from an older catalog server: {older_server}"),
        Ordering::Greater => "This reg-mock is older than the catalog server: update it (`brew \
                              upgrade regkit`, or the plugin's `scripts/install.sh`)"
            .to_owned(),
    };
    let (ours, _) = API_VERSION.split_once('.').expect("a version");
    Err(Refusal::new(
        "api_version",
        at,
        format!("catalog API {theirs}, and this reg-mock reads API {ours}. {remedy}"),
    ))
}

/// `POST /api/project/order`.
#[derive(Deserialize)]
pub struct LogicalOrder {
    pub project: ProjectRef,
    pub entries: Vec<Entry>,
    pub row_keys: Vec<RowKeys>,
    /// The tables of `entries` and `row_keys` whose years are school years.
    pub school_year_tables: Vec<String>,
    pub findings: Vec<Finding>,
}

#[derive(Deserialize)]
pub struct Finding {
    pub code: String,
    /// The project source's name; `None` for a finding about the whole project.
    pub source: Option<String>,
    pub path: String,
    pub message: String,
}

#[derive(Deserialize)]
pub struct ProjectRef {
    pub project_hash: String,
}

#[derive(Deserialize)]
pub struct Entry {
    pub source: String,
    pub binding: usize,
    pub table: String,
    /// The release of a shared day (a concurrent table's); `None` elsewhere.
    pub release: Option<String>,
    pub variable: String,
    pub period: Period,
    pub spelling: String,
    /// These four are the order table's alone.
    #[serde(default)]
    pub variable_name: String,
    #[serde(rename = "type", default)]
    pub dtype: Option<String>,
    #[serde(default)]
    pub value_set: Option<ValueSetRef>,
    #[serde(default)]
    pub classification: Option<String>,
}

#[derive(Deserialize)]
pub struct RowKeys {
    pub source: String,
    pub table: String,
    pub release: Option<String>,
    pub period: Period,
    pub columns: Vec<RowKeyColumn>,
}

#[derive(Deserialize)]
pub struct RowKeyColumn {
    pub variable: String,
    #[serde(default)]
    pub variable_name: String,
    pub spelling: String,
}

/// A page of `GET /api/segments/{table}?variable=…`.
#[derive(Deserialize)]
pub struct SegmentPage {
    pub items: Vec<Segment>,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Deserialize)]
pub struct Segment {
    pub variable: String,
    pub table: String,
    /// The release it belongs to, in a table two of whose releases share days.
    #[serde(default)]
    pub release: Option<String>,
    pub period: Period,
    #[serde(rename = "type", default)]
    pub dtype: Option<String>,
    #[serde(default)]
    pub length: Option<i64>,
    /// How a date held as text or a number is written.
    #[serde(default)]
    pub date_encoding: Option<Encoding>,
    /// The variable's values in place of a date.
    #[serde(default)]
    pub special_values: Vec<SpecialValue>,
    /// How the delivery writes the variable's codes, where stated.
    #[serde(default)]
    pub code_spelling: Option<CodeSpelling>,
    #[serde(default)]
    pub value_set: Option<ValueSetRef>,
    /// The classification version the values belong to; no code list by itself.
    #[serde(default)]
    pub classification: Option<String>,
    /// `yes` or `no`; a `no` segment's value set is no code list for its values.
    #[serde(default)]
    pub coded: Option<String>,
    #[serde(default)]
    pub identifier: Option<bool>,
    #[serde(default)]
    pub sensitive: Option<bool>,
    /// The held file and column of a steward catalog's row; absent elsewhere.
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub column: Option<String>,
}

#[derive(Deserialize)]
pub struct ValueSetRef {
    pub hash: String,
    /// The set's size, on a values page.
    #[serde(default)]
    pub n_items: Option<usize>,
}

/// A page of `GET /api/values?value_set=…`.
#[derive(Deserialize)]
pub struct ValuesPage {
    pub items: Vec<ValueItem>,
    pub value_set: ValueSetRef,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Deserialize)]
pub struct ValueItem {
    pub code: String,
    pub label: Option<String>,
    pub sentinel: bool,
}

/// `GET /api/codes/{ref}`: a classification version's whole list, without labels.
#[derive(Deserialize)]
pub struct ClassificationCodes {
    pub classification: String,
    pub groups: Vec<CodeGroup>,
    /// The missing-value codes among them.
    #[serde(default)]
    pub sentinels: Vec<String>,
}

#[derive(Deserialize)]
pub struct CodeGroup {
    /// The code one level up; absent for the codes with none.
    #[serde(default)]
    pub parent: Option<String>,
    pub codes: Vec<String>,
}

/// `resolve`, which a blocked `fetch` asks for the variables that have a column's name.
#[derive(Deserialize)]
pub struct Resolved {
    pub columns: Vec<ResolvedColumn>,
}

#[derive(Deserialize)]
pub struct ResolvedColumn {
    /// As asked.
    pub column: String,
    pub matches: Vec<ResolvedMatch>,
}

#[derive(Deserialize)]
pub struct ResolvedMatch {
    pub fqid: String,
    pub name: String,
    pub tables: Vec<ResolvedTable>,
}

#[derive(Deserialize)]
pub struct ResolvedTable {
    pub fqid: String,
    pub period: String,
}
