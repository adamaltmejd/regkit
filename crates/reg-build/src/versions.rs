//! The version of the classification a variable declares, chosen per column-year from the
//! names its code lists have (crates/DESIGN.md, "Classifications by variable").

use std::collections::{BTreeMap, BTreeSet};

use reg_core::Fqid;
use reg_frame::{Occurrence, ValueSet};
use reg_resolve::curation::apply::Classification;

pub(crate) struct Versions<'a> {
    classes: &'a [Classification],
    sets: &'a BTreeMap<&'a str, &'a ValueSet>,
    /// Curated non-canonical codes by value-set hash.
    sentinels: BTreeMap<String, BTreeSet<String>>,
}

pub(crate) struct Choice<'a> {
    /// The chosen version, or why the column-year takes none.
    pub version: Result<String, String>,
    /// The version is the declaration's own: no list name chose it.
    pub declared: bool,
    /// List names no version of the declared classification records.
    pub unknown: Vec<&'a str>,
}

impl<'a> Versions<'a> {
    pub(crate) fn new(
        classes: &'a [Classification],
        sets: &'a BTreeMap<&'a str, &'a ValueSet>,
        sentinels: BTreeMap<String, BTreeSet<String>>,
    ) -> Self {
        Self {
            classes,
            sets,
            sentinels,
        }
    }

    /// The families with a version that records one of `names`.
    pub(crate) fn families(&self, names: &BTreeSet<String>) -> BTreeSet<&'a str> {
        self.classes
            .iter()
            .filter(|c| c.list_names.iter().any(|n| names.contains(n)))
            .map(|c| c.family.as_str())
            .collect()
    }

    /// # Errors
    /// The declaration names no inventory classification or version.
    pub(crate) fn choose<'r>(
        &self,
        reference: &str,
        row: &'r Occurrence,
    ) -> Result<Choice<'r>, String> {
        let (versions, own) = declared(self.classes, reference)?;
        let family = &versions[0].family;
        let unknown = row
            .value_set_names
            .iter()
            .filter(|n| versions.iter().all(|c| !c.list_names.contains(n)))
            .map(String::as_str)
            .collect();
        let named: Vec<_> = versions
            .iter()
            .filter(|c| c.list_names.iter().any(|n| row.value_set_names.contains(n)))
            .collect();
        // The declaration's version speaks only for a column-year the source gives no list
        // name: codes alone would link a different list that happens to use them.
        let (class, declared) = match (&named[..], own) {
            ([class], _) => (Some(**class), false),
            ([], Some(own)) if row.value_set_names.is_empty() => (Some(own), true),
            _ => (None, false),
        };
        let version = match class {
            Some(class) => self.check(class, row),
            None if named.is_empty() => {
                let fits = own.map_or_else(String::new, |own| match self.check(own, row) {
                    Ok(fqid) => format!("; the codes fit the declared {fqid}"),
                    Err(reason) => format!("; {reason}"),
                });
                Err(format!(
                    "no version of class/{family} records a name of its lists {:?}{fits}",
                    row.value_set_names
                ))
            }
            None => Err(format!(
                "its list names {:?} name several versions of class/{family}",
                row.value_set_names
            )),
        };
        Ok(Choice {
            version,
            declared,
            unknown,
        })
    }

    /// Every code of the column-year's lists is the version's or one of its delivered
    /// codes, sentinels aside. Dots are not compared, and a code with no letter and no digit but zero is not checked.
    fn check(&self, class: &Classification, row: &Occurrence) -> Result<String, String> {
        let fqid = format!("class/{}/{}", class.family, class.version);
        let canonical: BTreeSet<String> = self
            .sets
            .get(class.valueset.as_str())
            .into_iter()
            .flat_map(|set| &set.items)
            .map(|item| undotted(&item.code))
            .chain(class.delivered_codes.iter().map(|c| undotted(c)))
            .collect();
        let outside: BTreeSet<&str> = row
            .valueset
            .iter()
            .chain(row.population_valuesets.iter().map(|p| &p.valueset))
            .flat_map(|hash| {
                let curated = self.sentinels.get(hash);
                self.sets
                    .get(hash.as_str())
                    .into_iter()
                    .flat_map(|set| &set.items)
                    .map(|item| item.code.as_str())
                    // Sentinels are literal codes, as where they are marked.
                    .filter(move |code| {
                        !curated.is_some_and(|s| s.contains(*code))
                            && !class.sentinel_codes.iter().any(|s| s.contains(*code))
                    })
            })
            .filter(|code| marks_a_class(code) && !canonical.contains(&undotted(code)))
            .collect();
        if outside.is_empty() {
            return Ok(fqid);
        }
        Err(format!(
            "{} codes of its lists are not in {fqid}: {:?}",
            outside.len(),
            outside.iter().take(5).collect::<Vec<_>>()
        ))
    }
}

/// The versions of the family a declaration names, and its own version where it names one.
///
/// # Errors
/// The declaration names no inventory classification or version.
pub(crate) fn declared<'a>(
    classes: &'a [Classification],
    reference: &str,
) -> Result<(Vec<&'a Classification>, Option<&'a Classification>), String> {
    let (family, own) = match reference.parse::<Fqid>() {
        Ok(Fqid::Classification { classification }) => (classification, None),
        Ok(Fqid::ClassVersion { family, version }) => (family, Some(version)),
        _ => return Err(unresolved(reference)),
    };
    let versions: Vec<_> = classes.iter().filter(|c| c.family == family).collect();
    let own = match own {
        Some(own) => Some(
            *versions
                .iter()
                .find(|c| c.version == own)
                .ok_or_else(|| unresolved(reference))?,
        ),
        None => None,
    };
    if versions.is_empty() {
        return Err(unresolved(reference));
    }
    Ok((versions, own))
}

pub(crate) fn undotted(code: &str) -> String {
    code.replace('.', "")
}

/// `false` of a missing-value mark (`.`, `*`) and a zero placeholder (`00000`).
fn marks_a_class(code: &str) -> bool {
    code.chars().any(|c| c.is_alphanumeric() && c != '0')
}

fn unresolved(reference: &str) -> String {
    format!("classification-reference-unresolved: classification {reference:?}")
}
