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
        let (family, own) = match reference.parse::<Fqid>() {
            Ok(Fqid::Classification { classification }) => (classification, None),
            Ok(Fqid::ClassVersion { family, version }) => (family, Some(version)),
            _ => return Err(unresolved(reference)),
        };
        let versions: Vec<_> = self.classes.iter().filter(|c| c.family == family).collect();
        if versions.is_empty()
            || own
                .as_ref()
                .is_some_and(|own| versions.iter().all(|c| c.version != *own))
        {
            return Err(unresolved(reference));
        }
        let unknown = row
            .value_set_names
            .iter()
            .filter(|n| versions.iter().all(|c| !c.list_names.contains(n)))
            .map(String::as_str)
            .collect();
        let named: Vec<_> = versions
            .iter()
            .filter(|c| {
                c.list_names
                    .iter()
                    .any(|n| row.value_set_names.contains(n))
            })
            .collect();
        let (class, declared) = match (&named[..], &own) {
            ([class], _) => (Some(**class), false),
            ([], Some(own)) => (versions.iter().find(|c| c.version == *own).copied(), true),
            _ => (None, false),
        };
        let version = match class {
            Some(class) => self.check(class, row),
            None if named.is_empty() => Err(format!(
                "no version of class/{family} records a name of its lists {:?}",
                row.value_set_names
            )),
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

    /// Every code of the column-year's lists is the version's, sentinels aside.
    fn check(&self, class: &Classification, row: &Occurrence) -> Result<String, String> {
        let fqid = format!("class/{}/{}", class.family, class.version);
        let canonical: BTreeSet<&str> = self
            .sets
            .get(class.valueset.as_str())
            .into_iter()
            .flat_map(|set| &set.items)
            .map(|item| item.code.as_str())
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
                    .filter(move |code| !curated.is_some_and(|s| s.contains(*code)))
            })
            .filter(|code| {
                !canonical.contains(code)
                    && !class.sentinel_codes.iter().flatten().any(|s| s == code)
            })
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

fn unresolved(reference: &str) -> String {
    format!("classification-reference-unresolved: classification {reference:?}")
}
