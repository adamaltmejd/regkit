//! Schema and policy loading (`reg_export_gate/DESIGN.md`, "Table file" and
//! "Policy format"). The schema is the shipped table file, by its bytes. The
//! policy's setup rules apply in the R gate's order: unreadable, not the format,
//! `format_version`, then the closed shape.

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{Caps, Finding, Refusal};

const POLICY_FORMAT: &str = "reg-export-gate/policy";
/// The one key size: `cell_key.R`'s, keys modulo 2^26.
const KEY_BITS: i32 = 26;
/// The support file's dimension naming each cell.
pub(crate) const CELL: &str = "cell";
/// The gate's own review flags, in the order a row lists them after the
/// pipeline's: the dominance rule's, and a count that divides back to its
/// persons.
pub(crate) const DOMINANCE: &str = "dominance";
pub(crate) const BALANCED_PANEL: &str = "balanced_panel";
/// The gate's flag on a row with a count whose cell key is 0 beside a truth.
pub(crate) const CELL_KEY_ZERO: &str = "cell_key_zero";
/// The gate's flags on a figure beside no non-zero contributor: one that is not
/// zero, and a 0, which says everyone in the group has 0.
pub(crate) const NONZERO_WITHOUT_CONTRIBUTORS: &str = "nonzero_without_contributors";
pub(crate) const ALL_ZERO: &str = "all_zero";
pub(crate) const SMALL_SHARE: &str = "small_share";
pub(crate) const ID_LIKE_LABELS: &str = "id_like_labels";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnType {
    Integer,
    Double,
    String,
    Boolean,
    Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Dimension,
    /// Gate-written from its truth (`units`) and cell key.
    Count,
    /// Gate-written from its truth (`units`) and cell key.
    PersonCount,
    Statistic,
    /// A true figure or a cell key: checked, never exported.
    CheckOnly,
    /// The pipeline's review flag: checked, never exported, shown in the review.
    ReviewFlag,
}

impl Role {
    /// A count of either kind: written by the gate, absent from staging.
    #[must_use]
    pub fn is_count(self) -> bool {
        matches!(self, Role::Count | Role::PersonCount)
    }

    /// Whether the column is published (in the export).
    #[must_use]
    pub fn is_published(self) -> bool {
        !matches!(self, Role::CheckOnly | Role::ReviewFlag)
    }

    /// Whether the pipeline writes the column (in staging).
    #[must_use]
    pub fn is_staged(self) -> bool {
        !self.is_count()
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: ColumnType,
    pub role: Role,
    /// The count or check-only column a statistic rests on.
    #[serde(default)]
    pub support: Option<String>,
    /// A statistic's second truth where non-null: the units of a row that
    /// counts another unit beside its persons (null on a persons-only row).
    #[serde(default)]
    pub unit_support: Option<String>,
    /// The check-only column holding a count's truth.
    #[serde(default)]
    pub units: Option<String>,
    /// The check-only column holding a count's cell key.
    #[serde(default)]
    pub cell_key: Option<String>,
    /// A count's persons: the count is floored on them too, and flagged
    /// `balanced_panel` when its truth divides back to them.
    #[serde(default)]
    pub persons: Option<String>,
    /// A floor of this statistic's own: the larger of it and the policy's
    /// `min_cell_count` applies.
    #[serde(default)]
    pub min_support: Option<i32>,
    /// The `rank` statistic's check-only count of every estimated parameter,
    /// absorbed levels included: the residual degrees-of-freedom rule's.
    #[serde(default)]
    pub parameters: Option<String>,
    /// Whether a statistic rests on its row's support cells (the file's `cells`).
    #[serde(default)]
    pub cells: Option<bool>,
    /// A statistic's two check-only `double` shares: the largest unit's share
    /// of its total, and the two largest units' combined share.
    #[serde(default)]
    pub dominance: Option<Vec<String>>,
    /// The check-only count of a mean's, standard deviation's or intercept-only
    /// estimate's contributors with a non-zero value; on 1 to the policy's
    /// `min_contributors` less one the gate suppresses the figure. A statistic
    /// with `dominance` names it.
    #[serde(default)]
    pub nonzero: Option<String>,
    /// A string dimension's closed set of values.
    #[serde(default)]
    pub values: Option<Vec<String>>,
    /// A dimension that is never null.
    #[serde(default)]
    pub required: Option<bool>,
    #[serde(default)]
    pub description: Option<String>,
}

/// A file's support cells: the support file, whose rows match this file's on
/// their shared dimensions, and the check-only truth no cell may exceed.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cells {
    pub file: String,
    pub within: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub name: String,
    #[serde(default)]
    pub cells: Option<Cells>,
    pub columns: Vec<Column>,
    #[serde(default)]
    pub description: Option<String>,
}

impl File {
    /// The column named `name`.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }

    /// The file with only the columns `keep` admits, in order.
    #[must_use]
    pub fn only(&self, keep: impl Fn(&Column) -> bool) -> File {
        let mut file = self.clone();
        file.columns.retain(keep);
        file
    }

    /// The file as staging holds it: the gate-written counts left out.
    #[must_use]
    pub fn staged(&self) -> File {
        self.only(|c| c.role.is_staged())
    }

    /// The file as exported: the check-only and review-flag columns left out.
    #[must_use]
    pub fn published(&self) -> File {
        self.only(|c| c.role.is_published())
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schema {
    pub format: String,
    pub format_version: u64,
    pub name: String,
    pub version: i32,
    #[serde(default)]
    pub description: Option<String>,
    pub files: Vec<File>,
    /// SHA-256 of the file with CRLF read as LF, for the receipt.
    #[serde(skip)]
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaRef {
    pub name: String,
    pub version: i32,
}

/// One p-table row: a true count, its noise, and the cell-key interval
/// `[lower, upper)` that selects it.
#[derive(Clone, Debug, Deserialize)]
pub struct PtableRow(pub i32, pub i32, pub Bound, pub Bound);

/// An interval bound: the double nearest its JSON text, as C's `strtod` (and
/// so the R gate, through jsonlite) reads it.
#[derive(Clone, Copy, Debug)]
pub struct Bound(pub f64);

impl<'de> Deserialize<'de> for Bound {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = Box::<serde_json::value::RawValue>::deserialize(d)?;
        let text = raw.get();
        // A JSON number only: Rust's parser would also take `inf` or `nan`.
        let number = text.starts_with(|c: char| c == '-' || c.is_ascii_digit());
        number
            .then(|| text.parse::<f64>().ok())
            .flatten()
            .map(Bound)
            .ok_or_else(|| serde::de::Error::custom("not a number"))
    }
}

/// The cell key method's parameters and p-table.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CellKey {
    /// A key is an integer below 2^`key_bits` (26, the only size), read as that
    /// integer over 2^`key_bits`.
    pub key_bits: i32,
    /// The largest noise.
    pub d: i32,
    /// The noise variance's bound; recorded, not used by the gate.
    pub v: f64,
    /// No count publishes 1..=`js`.
    pub js: i32,
    pub ptable: Vec<PtableRow>,
}

impl CellKey {
    /// The last true count with rows.
    fn last(&self) -> i64 {
        self.ptable
            .iter()
            .map(|r| i64::from(r.0))
            .max()
            .unwrap_or(0)
    }

    /// The noise for a true count `truth` (at least 0) and an in-range `key`:
    /// the row of `truth` (or the last row, for a larger truth) whose interval
    /// holds the key as a fraction. Exact: a key below 2^26 over 2^26 is the
    /// double it names, and each bound is the double its JSON text
    /// parses to, as in the R gate.
    pub(crate) fn noise(&self, truth: i64, key: i64) -> i64 {
        let row = truth.min(self.last());
        #[expect(clippy::cast_precision_loss, reason = "a key is below 2^26")]
        let at = key as f64 / f64::from(self.key_bits).exp2();
        self.ptable
            .iter()
            .find(|r| i64::from(r.0) == row && r.2.0 <= at && at < r.3.0)
            .map_or(0, |r| i64::from(r.1))
    }

    /// Every true count from 0 to the last has rows whose intervals tile
    /// [0, 1); no noise exceeds `d`; a true 0 publishes 0 and no true count
    /// publishes a negative count or one in 1..=`js`. A truth past the last row
    /// draws that row's noise, so every truth past it that is published (at or
    /// above `floor`) must land above `js` with the row's smallest noise.
    fn valid(&self, floor: i32) -> bool {
        let last = self.last();
        let (d, js) = (i64::from(self.d), i64::from(self.js));
        let tiled = (0..=last).all(|truth| {
            let mut rows: Vec<&PtableRow> = self
                .ptable
                .iter()
                .filter(|r| i64::from(r.0) == truth)
                .collect();
            rows.sort_by(|a, b| a.2.0.total_cmp(&b.2.0));
            #[expect(clippy::float_cmp, reason = "a tiling is exact")]
            let tiles = rows.first().is_some_and(|r| r.2.0 == 0.0)
                && rows.last().is_some_and(|r| r.3.0 == 1.0)
                && rows.windows(2).all(|w| w[0].3.0 == w[1].2.0)
                && rows.iter().all(|r| r.2.0 < r.3.0);
            tiles
                && rows.iter().all(|r| {
                    let published = truth + i64::from(r.1);
                    i64::from(r.1).abs() <= d
                        && published >= 0
                        && !(1..=js).contains(&published)
                        && (truth > 0 || published == 0)
                })
        });
        let smallest = self
            .ptable
            .iter()
            .filter(|r| i64::from(r.0) == last)
            .map(|r| i64::from(r.1))
            .min();
        self.key_bits == KEY_BITS
            && d >= 0
            && js >= 0
            && self.ptable.iter().all(|r| r.0 >= 0)
            && !self.ptable.is_empty()
            && tiled
            && smallest.is_some_and(|noise| (last + 1).max(i64::from(floor)) + noise > js)
    }
}

/// One (n, k) pair of the dominance rule; k is the double nearest its JSON
/// text, as a p-table bound is.
#[derive(Clone, Debug, Deserialize)]
pub struct DominanceRule(pub i32, pub Bound);

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub format: String,
    pub format_version: u64,
    pub name: String,
    pub version: i32,
    #[serde(default)]
    pub description: Option<String>,
    pub schema: SchemaRef,
    /// The floor on every truth a published figure rests on.
    pub min_cell_count: i32,
    /// The fewest non-zero contributors a figure that names `nonzero` may rest
    /// on, 0 aside; needed where the schema names `nonzero`.
    #[serde(default)]
    pub min_contributors: Option<i32>,
    /// The significant digits every non-null `double` statistic is rounded to;
    /// absent, none.
    #[serde(default)]
    pub statistic_significant_digits: Option<i32>,
    pub cell_key: CellKey,
    /// The (n, k) dominance rule: a magnitude is flagged `dominance` where its
    /// n largest units (n 1 or 2) hold at least the share k of its total.
    #[serde(default)]
    pub dominance: Option<Vec<DominanceRule>>,
    /// The closed list of review-flag codes; absent, a schema has no flag column.
    #[serde(default)]
    pub review_flags: Option<Vec<String>>,
    /// The public units: a row whose `unit` is one of them has its `n_units`
    /// published exact, floored on its persons only; absent, none.
    #[serde(default)]
    pub exact_units: Option<Vec<String>>,
    /// The most bytes a data file, staged or rewritten, may hold; absent,
    /// [`Caps::DEFAULT`]'s.
    #[serde(default)]
    pub max_file_bytes: Option<u32>,
    /// The most rows a data file may hold; absent, [`Caps::DEFAULT`]'s.
    #[serde(default)]
    pub max_rows: Option<u32>,
    /// Minimum published `rank` required to publish `r_squared` (required,
    /// positive integer; stock policy sets 3).
    pub r_squared_min_rank: i32,
    /// SHA-256 of the file with CRLF read as LF, for the receipt.
    #[serde(skip)]
    pub sha256: String,
}

impl Policy {
    /// The data files' size caps: the policy's, else the default's.
    pub(crate) fn caps(&self) -> Caps {
        Caps {
            bytes: self.max_file_bytes.map_or(Caps::DEFAULT.bytes, u64::from),
            rows: self.max_rows.map_or(Caps::DEFAULT.rows, u64::from),
        }
    }

    /// Whether `code` is one of the policy's review flags.
    pub(crate) fn flags(&self, code: &str) -> bool {
        self.review_flags
            .as_ref()
            .is_some_and(|codes| codes.iter().any(|c| c == code))
    }

    /// Whether `unit` is one the policy declares public.
    pub(crate) fn exact_unit(&self, unit: &str) -> bool {
        self.exact_units
            .as_ref()
            .is_some_and(|units| units.iter().any(|u| u == unit))
    }

    /// The dominance rule: one pair per n (1 or 2, all two shares can
    /// evaluate), each k in (0, 1], and `dominance` among the review flags.
    fn valid_dominance(&self, rules: &[DominanceRule]) -> bool {
        let ns: HashSet<i32> = rules.iter().map(|r| r.0).collect();
        !rules.is_empty()
            && ns.len() == rules.len()
            && rules
                .iter()
                .all(|r| (1..=2).contains(&r.0) && r.1.0 > 0.0 && r.1.0 <= 1.0)
            && self.flags(DOMINANCE)
    }

    /// Each size cap the policy sets is at least 1 and at most the ceiling's.
    fn within_ceiling(&self) -> bool {
        let within = |field: Option<u32>, ceiling: u64| {
            field.is_none_or(|n| (1..=ceiling).contains(&u64::from(n)))
        };
        within(self.max_file_bytes, Caps::CEILING.bytes)
            && within(self.max_rows, Caps::CEILING.rows)
    }
}

/// `^[a-z0-9][a-z0-9_-]*$`
pub(crate) fn is_slug(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

/// A slug ending in `.parquet`, so `receipt.json` can never be a data file.
pub(crate) fn is_file_name(s: &str) -> bool {
    s.strip_suffix(".parquet").is_some_and(is_slug)
}

/// `^[a-z][a-z0-9_]*$`
fn is_column_name(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Non-empty and without a repeat.
fn distinct(items: &[String]) -> bool {
    !items.is_empty() && items.iter().collect::<HashSet<_>>().len() == items.len()
}

/// The file's basename, the only part of a toolkit path a finding names.
fn where_of(path: Option<&Path>) -> Option<String> {
    path.and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
}

fn setup(rule: &'static str, file: Option<&str>) -> Refusal {
    Refusal::setup(match file {
        Some(file) => Finding::file(rule, file),
        None => Finding::rule(rule),
    })
}

/// The file's bytes and parsed JSON, or `None` for a missing path, a folder,
/// unreadable bytes or invalid JSON.
fn read_json(path: Option<&Path>) -> Option<(Vec<u8>, Value)> {
    let path = path?;
    if path.is_dir() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let doc = serde_json::from_slice(&bytes).ok()?;
    Some((bytes, doc))
}

/// The policy's staged checks: the format string, then `format_version` exactly
/// the integer 1.
fn check_format(doc: &Value, file: Option<&str>) -> Result<(), Refusal> {
    if doc.get("format").and_then(Value::as_str) != Some(POLICY_FORMAT) {
        return Err(setup("policy_invalid", file));
    }
    // `1.0` is a float in serde_json and not 1 here, as in jsonlite.
    if doc.get("format_version").and_then(Value::as_u64) != Some(1) {
        return Err(setup("policy_version", file));
    }
    Ok(())
}

/// Deserialized from the bytes, not the parsed value, so a duplicate key is
/// refused rather than resolved to one of its values.
fn typed<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    serde_json::from_slice(bytes).ok()
}

/// Whether `bytes` are the shipped table file's, the only one the gate reads.
/// CRLF reads as LF, as for the pinned files in MONA's `run.R`, so an upload
/// that rewrites line endings keeps the file.
fn is_shipped_schema(bytes: &[u8]) -> bool {
    let (_, shipped) = STOCK
        .iter()
        .find(|(file, _)| file.ends_with(".schema.json"))
        .expect("a stock table file");
    reg_base::crlf_as_lf(bytes) == reg_base::crlf_as_lf(shipped)
}

pub(crate) fn load_schema(path: Option<&Path>) -> Result<Schema, Refusal> {
    let file = where_of(path);
    let file = file.as_deref();
    let (bytes, _) = read_json(path).ok_or_else(|| setup("schema_unreadable", file))?;
    if !is_shipped_schema(&bytes) {
        return Err(setup("schema_invalid", file));
    }
    let mut schema: Schema = typed(&bytes).expect("the shipped table file parses");
    schema.sha256 = reg_base::sha256_lf_hex(&bytes);
    Ok(schema)
}

/// The stock files: the schema and policy the toolkit ships
/// (`reg_export_gate/schemas/`), compiled in, each by its file name
/// (`<name>.schema.json`, `<name>.policy.json`). `stock --out` writes them, and
/// a runner server's config names them by `name`.
pub const STOCK: [(&str, &[u8]); 2] = [
    (
        "aggregates.schema.json",
        include_bytes!("../../../reg_export_gate/schemas/aggregates.schema.json"),
    ),
    (
        "aggregates-min10.policy.json",
        include_bytes!("../../../reg_export_gate/schemas/aggregates-min10.policy.json"),
    ),
];

/// A warning when `policy` keeps the name and version of a stock policy but
/// not its bytes: an edit a reader of the receipt would take for the stock one.
pub(crate) fn edited_shipped_policy(policy: &Policy) -> Option<String> {
    let edited = STOCK
        .iter()
        .filter(|(file, _)| file.ends_with(".policy.json"))
        .any(|(_, bytes)| {
            let stock: Policy = typed(bytes).expect("a stock policy parses");
            policy.name == stock.name
                && policy.version == stock.version
                && policy.sha256 != reg_base::sha256_lf_hex(bytes)
        });
    edited.then(|| {
        format!(
            "warning: policy {} version {} differs from the policy of that name and version \
             this gate ships; give an edited policy its own name or a new version",
            policy.name, policy.version
        )
    })
}

/// The line beside a `setup` refusal, for the caller to show, when the project
/// pins another table file than the shipped one: a schema that is not those
/// bytes, or a policy naming the shipped schema at another version. The
/// refusal's code is unchanged.
#[must_use]
pub fn stale_pin_note(schema: Option<&Path>, policy: Option<&Path>) -> Option<String> {
    let (_, stock) = STOCK.iter().find(|(f, _)| f.ends_with(".schema.json"))?;
    let stock: Value = serde_json::from_slice(stock).ok()?;
    let (name, reads) = (stock["name"].as_str()?, stock["version"].as_i64()?);
    let other_file = read_json(schema).is_some_and(|(bytes, _)| !is_shipped_schema(&bytes));
    let other_version = read_json(policy).is_some_and(|(_, d)| {
        d["schema"]["name"] == name && d["schema"]["version"].as_i64().is_some_and(|v| v != reads)
    });
    (other_file || other_version).then(|| {
        format!(
            "this gate reads only the {name} schema version {reads} it ships: move the project \
             to the plugin's current pinned files, see \"Schema migrations\" in the regkit \
             plugin's research skill, references/export-gate.md"
        )
    })
}

/// Whether the policy is one for the schema: it names it, and holds what its
/// columns need.
fn written_for(policy: &Policy, schema: &Schema) -> bool {
    let columns = || schema.files.iter().flat_map(|f| &f.columns);
    let unflagged = policy.review_flags.is_none() && columns().any(|c| c.role == Role::ReviewFlag);
    // The gate's own flags and thresholds need their rule and their code.
    let shares = columns().any(|c| c.dominance.is_some()) && policy.dominance.is_none();
    let panels = columns().any(|c| c.persons.is_some()) && !policy.flags(BALANCED_PANEL);
    let contributors = columns().any(|c| c.nonzero.is_some()) && policy.min_contributors.is_none();
    policy.schema.name == schema.name
        && policy.schema.version == schema.version
        && !(unflagged || shares || panels || contributors)
}

pub(crate) fn load_policy(path: Option<&Path>, schema: &Schema) -> Result<Policy, Refusal> {
    let file = where_of(path);
    let file = file.as_deref();
    if !path.is_some_and(Path::exists) {
        return Err(setup("policy_missing", file));
    }
    let (bytes, doc) = read_json(path).ok_or_else(|| setup("policy_unreadable", file))?;
    check_format(&doc, file)?;
    let invalid = || setup("policy_invalid", file);
    let mut policy: Policy = typed(&bytes).ok_or_else(invalid)?;
    policy.sha256 = reg_base::sha256_lf_hex(&bytes);
    let ok = is_slug(&policy.name)
        && policy.version >= 1
        && policy.schema.version >= 1
        && policy.min_cell_count >= 1
        && policy.min_contributors.is_none_or(|n| n >= 1)
        // 17 digits name every double, so more would be no rule at all.
        && policy
            .statistic_significant_digits
            .is_none_or(|d| (1..=17).contains(&d))
        && policy.cell_key.valid(policy.min_cell_count)
        && policy
            .review_flags
            .as_ref()
            .is_none_or(|codes| distinct(codes) && codes.iter().all(|c| is_column_name(c)))
        && policy
            .exact_units
            .as_ref()
            .is_none_or(|units| distinct(units) && units.iter().all(|u| is_column_name(u)))
        && policy.dominance.as_ref().is_none_or(|rules| policy.valid_dominance(rules))
        && policy.within_ceiling()
        && policy.r_squared_min_rank >= 1
        // Only an absent cap takes the default: serde reads a null as absent.
        && ["max_file_bytes", "max_rows"]
            .iter()
            .all(|key| doc.get(key).is_none_or(|v| !v.is_null()));
    if !ok {
        return Err(invalid());
    }
    if !written_for(&policy, schema) {
        return Err(setup("policy_schema_mismatch", file));
    }
    Ok(policy)
}
