//! The mock spec (`mock_spec.json`): everything `generate` reads, compiled from the
//! project, the saved catalog answers and the rules (crates/reg-mock/DESIGN.md). Closed
//! and versioned: an unknown field anywhere is a refusal.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::sync::Arc;

use reg_core::manifest::{Encoding, Range, Storage};
use reg_core::project::{ColumnType, ExtractFormat};
pub use reg_core::project::{
    DateFormat, DecimalMark, LineEnd, MissingText, Quote, Separator, TextEncoding, TextExtension,
    TextLayout, Unit,
};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// The spec `version` this crate writes and reads.
pub const SPEC_VERSION: u32 = 4;

/// The document holds one field more than the struct: `code_lists`, which its columns and
/// pool attributes name (the `Serialize` and `Deserialize` below).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Spec {
    pub version: u32,
    pub format: ExtractFormat,
    pub layout: Layout,
    pub project: SpecProject,
    /// The catalog generation the saved answers came from.
    pub catalog_generation: String,
    /// The share of values written missing (NULL, or a sentinel code where the column
    /// has one) unless a column states its own.
    pub null_rate: f64,
    /// Key pools (simulated event entities below the unit) drawn once per unit and year
    /// and referenced from any file.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub keys: BTreeMap<String, SpecKeyPool>,
    pub files: Vec<SpecFile>,
}

impl Spec {
    /// Every code list a column or a pool attribute names.
    fn lists_mut(&mut self) -> impl Iterator<Item = &mut Codes> {
        let columns = self.files.iter_mut().flat_map(|f| &mut f.columns);
        let attributes = self
            .keys
            .values_mut()
            .flat_map(|p| p.attributes.values_mut());
        columns
            .map(|c| &mut c.codes)
            .chain(attributes.filter_map(|a| match a {
                SpecPoolAttribute::Code { codes } => Some(codes),
                SpecPoolAttribute::Date { .. } => None,
            }))
    }

    /// Give each name its list of `lists`, shared by the columns that name it.
    fn resolve(&mut self, lists: BTreeMap<String, CodeList<String>>) -> Result<(), String> {
        let lists: BTreeMap<String, Arc<Vec<Code>>> = lists
            .into_iter()
            .map(|(name, list)| (name, Arc::new(list.into_codes())))
            .collect();
        let mut used = BTreeSet::new();
        for codes in self.lists_mut() {
            if let Some(name) = codes.name.take() {
                codes.list = lists
                    .get(&name)
                    .ok_or_else(|| format!("no list {name:?} in code_lists"))?
                    .clone();
                used.insert(name);
            }
        }
        match lists.keys().find(|name| !used.contains(*name)) {
            Some(name) => Err(format!("nothing names the list {name:?} of code_lists")),
            None => Ok(()),
        }
    }
}

impl Serialize for Spec {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        struct Fields<'a>(&'a Spec);
        impl Serialize for Fields<'_> {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                Spec::serialize(self.0, serializer)
            }
        }
        #[derive(Serialize)]
        struct Document<'a> {
            #[serde(flatten)]
            fields: Fields<'a>,
            #[serde(skip_serializing_if = "BTreeMap::is_empty")]
            code_lists: BTreeMap<String, CodeList<&'a str>>,
        }
        // A column without codes leaves its field out, so it names no list.
        let columns = self.files.iter().flat_map(|f| &f.columns);
        let attributes = self.keys.values().flat_map(|p| p.attributes.values());
        let code_lists = columns
            .map(|c| &c.codes)
            .filter(|codes| !codes.is_empty())
            .chain(attributes.filter_map(|a| match a {
                SpecPoolAttribute::Code { codes } => Some(codes),
                SpecPoolAttribute::Date { .. } => None,
            }))
            .map(|codes| {
                let list = CodeList::of(codes);
                (list.name(), list)
            })
            .collect();
        Document {
            fields: Fields(self),
            code_lists,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Spec {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut document = Value::deserialize(deserializer)?;
        let lists: BTreeMap<String, Value> = match document
            .as_object_mut()
            .and_then(|d| d.remove("code_lists"))
        {
            Some(lists) => serde_json::from_value(lists).map_err(D::Error::custom)?,
            None => BTreeMap::new(),
        };
        // Each on its own: the reader of the whole spec compares the lists by their
        // hashes, so it never looks at one under another name.
        let lists = lists
            .into_iter()
            .map(|(name, list)| match crate::from_json(&list) {
                Ok(list) => Ok((name, list)),
                Err(e) => {
                    // A path error leads with "/" or ":"; a serde message has neither.
                    let colon = if e.starts_with(['/', ':']) { "" } else { ": " };
                    Err(D::Error::custom(format!("code_lists/{name}{colon}{e}")))
                }
            })
            .collect::<Result<_, _>>()?;
        let mut spec = Spec::deserialize(document).map_err(D::Error::custom)?;
        spec.resolve(lists).map_err(D::Error::custom)?;
        Ok(spec)
    }
}

/// The codes a column or a pool attribute draws from. The spec writes each distinct list
/// once, in `code_lists` under the hash of its content, and holds that name here; reading a
/// spec resolves it, so columns of one list share it in memory too.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Codes {
    list: Arc<Vec<Code>>,
    /// The name read from a spec, until [`Spec`]'s reader resolves it.
    name: Option<String>,
}

impl Codes {
    pub(crate) fn to_mut(&mut self) -> &mut Vec<Code> {
        Arc::make_mut(&mut self.list)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

impl Deref for Codes {
    type Target = [Code];

    fn deref(&self) -> &[Code] {
        &self.list
    }
}

impl From<Vec<Code>> for Codes {
    fn from(codes: Vec<Code>) -> Self {
        Self {
            list: Arc::new(codes),
            name: None,
        }
    }
}

impl Serialize for Codes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&CodeList::of(self).name())
    }
}

impl<'de> Deserialize<'de> for Codes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self {
            list: Arc::default(),
            name: Some(String::deserialize(deserializer)?),
        })
    }
}

/// One list of `code_lists`: what `generate` reads of it, so no labels. The values and the
/// missing-value codes each keep their order, which is all a draw depends on.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CodeList<S> {
    #[serde(default = "Vec::new", skip_serializing_if = "Vec::is_empty")]
    codes: Vec<S>,
    #[serde(default = "Vec::new", skip_serializing_if = "Vec::is_empty")]
    sentinels: Vec<S>,
}

impl<'a> CodeList<&'a str> {
    fn of(codes: &'a [Code]) -> Self {
        let held = |sentinel: bool| {
            codes
                .iter()
                .filter(|c| c.sentinel == sentinel)
                .map(|c| c.code.as_str())
                .collect()
        };
        Self {
            codes: held(false),
            sentinels: held(true),
        }
    }

    fn name(&self) -> String {
        reg_core::sha256_hex(serde_json::to_string(self).expect("strings serialize"))
    }
}

impl CodeList<String> {
    fn into_codes(self) -> Vec<Code> {
        let code = |sentinel| {
            move |code| Code {
                code,
                label: None,
                sentinel,
            }
        };
        let codes = self.codes.into_iter().map(code(false));
        codes
            .chain(self.sentinels.into_iter().map(code(true)))
            .collect()
    }
}

/// A compiled key pool (simulated event entity below the unit): drawn once per unit and
/// year on its own random stream, with attributes drawn once per instance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecKeyPool {
    pub unit: Unit,
    pub mean: f64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, SpecPoolAttribute>,
}

/// One compiled attribute of a [`SpecKeyPool`], drawn once per instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SpecPoolAttribute {
    /// A day within the instance's year, optionally on or after another date attribute
    /// of the same pool.
    Date {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<String>,
    },
    /// A code drawn from `codes`.
    Code { codes: Codes },
}

/// `delivery`: the steward's order file named the files and columns, so they are the
/// runner's. `standard`: no delivery layout was known; files follow
/// [`crate::compile::standard_file_name`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Delivery,
    Standard,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecProject {
    pub name: String,
    pub hash: String,
}

/// One output file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecFile {
    /// Optional relative subfolder path inside the output folder (`delivery.path`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The file name without its extension.
    pub name: String,
    /// The project source it delivers (the first, when several share it).
    pub source: String,
    pub unit: Unit,
    #[serde(default)]
    pub population: Population,
    /// The expected rows per eligible unit and year (or per instance of `per_key`).
    pub rows_per_unit: f64,
    /// The key pool this file's rows hang off, when `rows_per_unit` is per pool instance
    /// rather than per unit and year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_key: Option<String>,
    /// The years the file holds, ascending; empty for a timeless table.
    #[serde(default)]
    pub years: Vec<i32>,
    pub columns: Vec<SpecColumn>,
    /// The rows the runner keeps by code (crates/DESIGN.md, "Row filters by code"): a
    /// generated row whose value in the filter's column it does not admit is dropped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_filter: Option<reg_core::manifest::CodeFilter>,
    /// Delimited text layout, when `project_data.json`'s `delivery.layout` states one:
    /// the file is written as text in this layout whatever [`Spec::format`] says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<TextLayout>,
    /// True for a file coming from a manual source (`Source::Manual`), so a steward
    /// delivery spec (`Layout::Delivery`) keeps runner-file guards (`path`, `text`) on
    /// materialized files while allowing them on manual files in the same project.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub manual: bool,
}

impl SpecFile {
    /// The format this file is written in: text ([`ExtractFormat::Csv`]) when it carries
    /// a delimited text layout, else the spec's default format.
    #[must_use]
    pub fn effective_format(&self, default: ExtractFormat) -> ExtractFormat {
        if self.text.is_some() {
            ExtractFormat::Csv
        } else {
            default
        }
    }

    /// The extension this file is written with.
    #[must_use]
    pub fn extension(&self, default: ExtractFormat) -> &'static str {
        self.text
            .as_ref()
            .map_or_else(|| default.as_str(), |t| t.extension.as_str())
    }

    /// The file's relative stem for diagnostics (`<path>/<name>` when nested, else
    /// `<name>`), preserving root locations while distinguishing same-stem files in
    /// different folders.
    #[must_use]
    pub fn display_stem(&self) -> String {
        match &self.path {
            Some(rel) => format!("{rel}/{}", self.name),
            None => self.name.clone(),
        }
    }
}

/// Which units a register holds in a year. Absent bounds mean no limit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Population {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_min: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_max: Option<u8>,
    /// Also units dead or emigrated before the year (a cause-of-death register).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub include_departed: bool,
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecColumn {
    /// The column name in the file.
    pub name: String,
    /// A `.dta` file's name for it, when `name` is not a Stata name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stata_name: Option<String>,
    /// A `.dta` variable label: the full name of an aliased column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The type values are drawn and written in, after the precedence of
    /// [`crate::compile::resolve_type`].
    #[serde(rename = "type")]
    pub dtype: ColumnType,
    /// The SQL storage the runner writes the column from: the held storage, or `bigint`
    /// for an SCB löpnummer (the order's `lopnr`); absent when unknown or when the
    /// project overrides the type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<Storage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<i64>,
    /// The documented codes a coded column draws from.
    #[serde(default, skip_serializing_if = "Codes::is_empty")]
    pub codes: Codes,
    /// The unit attribute the value comes from, instead of a draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<Attribute>,
    /// The key pool whose instance id this column writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A key pool's attribute (`<pool>.<attribute>`) whose instance value this column
    /// writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_attribute: Option<String>,
    /// The attribute's values as this column codes them (`female` → `2`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub map: BTreeMap<String, String>,
    /// How the column writes a date it holds as text or a number: a period column's
    /// (the order file's row filter or `delivery.period`), the project's
    /// `stored.date_encoding`, or the catalog's. On a column with no other source of
    /// values it means a drawn date. Absent: a period column writes the plain year, and
    /// a birth or death date `YYYYMMDD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<Encoding>,
    /// The values a date column holds in place of a date (`19000101`), and forms for a
    /// date with an unknown part (`YYYYMM00`), in year-month-day digits. A missing draw
    /// writes one of them, except in a period column.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub special_values: Vec<String>,
    /// A spell table's row filter ranges, on its start and end columns: the start is
    /// drawn on or before a range's `to` and the end on or after its `from`, so every
    /// mock spell passes the runner's overlap filter (crates/reg-mock/DESIGN.md).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spell: Vec<Range>,
    /// The years the column is held in, when fewer than its file's; it is missing in
    /// the file's other years.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub years: Vec<i32>,
    /// The catalog flags the column an identifier.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub identifier: bool,
    /// Protected key column (such as a row-key component or carried key) without an
    /// `identifier` flag: refused for `weights` and `quantiles` in saved specs too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub protected: bool,
    /// The steward's order file flags this column an SCB löpnummer (`manifest::Column::lopnr`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lopnr: bool,
    /// This column is entered by hand and its `codes` are project-owned (`manual.codes`
    /// in `project_data.json`), so pool references must stay within them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub project_codes: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub null_rate: Option<f64>,
    /// The probability that a row of an amount is forced to 0 (one most units lack), as
    /// its own code 0 on a coded column; `null_rate` applies to the other rows, whose
    /// ordinary draw may also be 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_rate: Option<f64>,
    /// Relative code weights (`{code: share}`, optional `"(other)"` spread over unlisted
    /// drawable codes): reweights the column's existing codes and adds none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<BTreeMap<String, f64>>,
    /// The five published quantiles (`p10`, `p25`, `p50`, `p75`, `p90`) for an uncoded
    /// numeric or date column (dates as day numbers since 1970-01-01).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantiles: Option<Quantiles>,
    /// The least value a numeric `quantiles` draw takes; without it, 0 when no quantile
    /// is below 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// Semantic scale for `quantiles` (`integer`, `continuous`, or `date`), preserved
    /// from the catalog/project so a catalog `integer` stored as `float64` draws integers
    /// and a catalog `date` stored as `int32`/`text` writes it in its encoding via `date_cell`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantile_scale: Option<QuantileScale>,
    /// The separator of a packed column (the order file's `packed`): each value is one to
    /// three codes joined by it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "reg_core::manifest::packed"
    )]
    pub packed: Option<String>,
}

impl SpecColumn {
    /// Whether the column is an identifier or a held löpnummer.
    pub(crate) fn is_id(&self) -> bool {
        self.identifier || self.dtype == ColumnType::Identifier || self.lopnr
    }
}

/// The special `weights` key whose share is spread evenly over drawable codes not
/// otherwise listed in `weights`.
pub const OTHER_WEIGHT_KEY: &str = "(other)";

/// Semantic scale for [`SpecColumn::quantiles`], independent of physical storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuantileScale {
    /// Whole numbers (catalog/manual `integer`, or integer/scale-0 storage).
    Integer,
    /// Continuous numeric values (decimal or floating storage).
    Continuous,
    /// Calendar day numbers since 1970-01-01, written natively or in the column's
    /// encoding (`YYYYMMDD` without one).
    Date,
}

/// The five published quantiles (`p10`, `p25`, `p50`, `p75`, `p90`) from `describe_data.R`
/// (`quantiles.parquet`): numbers on numeric columns, day numbers since 1970-01-01 on
/// date and datetime columns.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quantiles {
    pub p10: f64,
    pub p25: f64,
    pub p50: f64,
    pub p75: f64,
    pub p90: f64,
}

impl Quantiles {
    /// The five quantiles in order `(p10, p25, p50, p75, p90)`.
    #[must_use]
    pub const fn as_array(self) -> [f64; 5] {
        [self.p10, self.p25, self.p50, self.p75, self.p90]
    }

    /// Piecewise-linear inverse-CDF draw at `u` in `[0, 1)`, extending the outer
    /// `[p10, p25]` and `[p75, p90]` slopes into the lower `[0, 0.10)` and upper
    /// `(0.90, 1)` tails.
    #[must_use]
    pub fn sample(self, u: f64) -> f64 {
        fn lerp(a: f64, b: f64, t: f64) -> f64 {
            let d = b - a;
            if d.is_finite() {
                a + t * d
            } else {
                // Avoid `0.0 * inf = NaN` when endpoints span past `f64::MAX`.
                a * (1.0 - t) + b * t
            }
        }
        if u < 0.25 {
            lerp(self.p10, self.p25, (u - 0.10) / 0.15)
        } else if u < 0.50 {
            lerp(self.p25, self.p50, (u - 0.25) / 0.25)
        } else if u < 0.75 {
            lerp(self.p50, self.p75, (u - 0.50) / 0.25)
        } else {
            lerp(self.p75, self.p90, (u - 0.75) / 0.15)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Code {
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// A missing-value code (`okänd`, `uppgift saknas`), drawn as a missing value. One that
    /// is no value of the column's type (`.` in a numeric column) is never written.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sentinel: bool,
}

/// Codes drawn as non-missing values: non-sentinel codes, or all codes when the list
/// documents sentinels only (never invent values outside the list).
pub(crate) fn drawable_codes(codes: &[Code]) -> impl Iterator<Item = &str> {
    let all_sentinel = codes.iter().all(|c| c.sentinel);
    codes
        .iter()
        .filter(move |c| !c.sentinel || all_sentinel)
        .map(|c| c.code.as_str())
}

/// Non-sentinel codes of a column: the only codes `weights` and `"(other)"` may weight.
/// Unweighted draws keep [`drawable_codes`]'s all-sentinel fallback.
pub(crate) fn non_sentinel_codes(codes: &[Code]) -> impl Iterator<Item = &str> {
    codes
        .iter()
        .filter(|c| !c.sentinel)
        .map(|c| c.code.as_str())
}

/// The years the population must cover: every file's and column's years, or 2024 when
/// every file is timeless.
pub(crate) fn window(files: &[SpecFile]) -> (i32, i32) {
    let years = files.iter().flat_map(|f| {
        f.years
            .iter()
            .chain(f.columns.iter().flat_map(|c| &c.years))
    });
    let (min, max) = years.fold((i32::MAX, i32::MIN), |(lo, hi), &y| (lo.min(y), hi.max(y)));
    if min > max { (2024, 2024) } else { (min, max) }
}

/// The years a file emits rows in: its own, or `last` for a timeless file.
pub(crate) fn file_years(file: &SpecFile, last: i32) -> Vec<i32> {
    if file.years.is_empty() {
        vec![last]
    } else {
        file.years.clone()
    }
}

/// The emitted years each used key pool is referenced in, sorted ascending. Pools no
/// file uses via `per_key` are absent.
pub(crate) fn used_pool_years(spec: &Spec, last: i32) -> BTreeMap<&str, Vec<i32>> {
    let mut by_pool: BTreeMap<&str, std::collections::BTreeSet<i32>> = BTreeMap::new();
    for file in &spec.files {
        if let Some(pool_name) = file.per_key.as_deref()
            && spec.keys.contains_key(pool_name)
        {
            by_pool
                .entry(pool_name)
                .or_default()
                .extend(file_years(file, last));
        }
    }
    by_pool
        .into_iter()
        .map(|(name, years)| (name, years.into_iter().collect()))
        .collect()
}

/// A value a column takes from the unit rather than from a draw, so that a person's
/// age, sex and keys agree across every file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attribute {
    PersonKey,
    /// The person's mother's and father's keys in the population, missing when unknown.
    MotherKey,
    FatherKey,
    FirmKey,
    /// The made-up id of a unit that is neither a person nor a firm (a workplace, a
    /// school), as `unit_key` marks it.
    UnitKey,
    Sex,
    BirthYear,
    BirthDate,
    Age,
    County,
    Municipality,
    DeathDate,
    /// The row's year, in the column's own encoding.
    Year,
    /// A spell table's end, in the column's own encoding: the later of the row's year's
    /// last day and its spell range's `from`, so a mock spell ends on or after its start.
    YearEnd,
}

impl Attribute {
    /// Whether the value is a unit's key.
    #[must_use]
    pub fn is_key(self) -> bool {
        matches!(
            self,
            Self::PersonKey | Self::MotherKey | Self::FatherKey | Self::FirmKey | Self::UnitKey
        )
    }

    /// The id of a row's own unit.
    #[must_use]
    pub fn key_of(unit: Unit) -> Self {
        match unit {
            Unit::Person => Self::PersonKey,
            Unit::Firm => Self::FirmKey,
            _ => Self::UnitKey,
        }
    }

    /// Whether a file whose rows are about `unit` may take the attribute: a person or
    /// firm file reads the person, their employer or the firm; another kind has only its
    /// ids and the row's year.
    #[must_use]
    pub fn allowed_on(self, unit: Unit) -> bool {
        match self {
            Self::Year | Self::YearEnd => true,
            Self::UnitKey => !unit.is_person_or_firm(),
            _ => unit.is_person_or_firm(),
        }
    }
}
