//! Ids proposed for the variables a ledger does not name, by the label-slug rule
//! (`crates/DESIGN.md`, "The ledger"). Proposals only: a person commits them.

use std::collections::{BTreeMap, BTreeSet};

use crate::ledger::anchor_targets;
use crate::{Ledger, Resolved, Variable, slugify};

/// The longest id the rule builds from a label and a column.
const LIMIT: usize = 60;

/// A parenthetical of one of these, or of the variable's stated unit, is left out of a
/// label's slug.
const UNITS: [&str; 12] = [
    "%", "dagar", "kr", "kronor", "mkr", "månader", "procent", "sek", "timmar", "tkr", "veckor",
    "år",
];

pub struct Proposal {
    pub id: String,
    /// An anchor that reaches this variable alone; `None` where none does.
    pub anchor: Option<String>,
    /// The id the builder gives it until then, from its column.
    pub builder: String,
    pub label: String,
}

/// One proposal for each variable of `resolved` that `ledger` does not name, in anchor
/// order. No existing id changes, and none is proposed again.
#[must_use]
pub fn propose_ids(resolved: &Resolved, ledger: &Ledger) -> Vec<Proposal> {
    let variables = &resolved.variables;
    let latest = variables
        .iter()
        .map(|v| label_slug(&v.label, v))
        .collect::<Vec<_>>();
    // Each variable's labels of all periods, newest first.
    let periods = variables
        .iter()
        .map(|v| {
            let mut runs = v.texts.iter().collect::<Vec<_>>();
            runs.sort_by(|a, b| b.period.cmp(&a.period));
            runs.iter()
                .filter_map(|run| label_slug(&run.label, v))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    // How many variables state a slug as their latest label, and in any period.
    let mut now = BTreeMap::<&str, usize>::new();
    for slug in latest.iter().flatten() {
        *now.entry(slug).or_default() += 1;
    }
    let mut ever = BTreeMap::<&str, usize>::new();
    for (latest, periods) in latest.iter().zip(&periods) {
        let stated = latest.iter().chain(periods).map(String::as_str);
        for slug in stated.collect::<BTreeSet<_>>() {
            *ever.entry(slug).or_default() += 1;
        }
    }

    let mut taken = resolved
        .tables
        .iter()
        .filter_map(|t| t.slug.clone())
        .chain(ledger.variables.keys().cloned())
        .chain(ledger.retired.iter().cloned())
        .chain(
            variables
                .iter()
                .filter(|v| v.pinned)
                .map(|v| v.slug.clone()),
        )
        .collect::<BTreeSet<_>>();
    let mut unnamed = (0..variables.len())
        .filter(|&i| !variables[i].pinned)
        .map(|i| {
            let (anchor, column) = anchor(resolved, i);
            (anchor, column, i)
        })
        .collect::<Vec<_>>();
    unnamed.sort();
    unnamed
        .into_iter()
        .map(|(anchor, column, i)| {
            let variable = &variables[i];
            let column = slugify(&column);
            // The latest label where this variable alone states it, else the newest
            // label no other variable has ever stated.
            let current = latest[i]
                .as_ref()
                .filter(|slug| now[slug.as_str()] == 1 && free(slug, &taken));
            let own = current.or_else(|| {
                periods[i]
                    .iter()
                    .find(|slug| ever[slug.as_str()] == 1 && free(slug, &taken))
            });
            let id = if let Some(slug) = own {
                slug.clone()
            } else {
                let label = latest[i]
                    .as_ref()
                    .or_else(|| periods[i].first())
                    .filter(|label| **label != column);
                let with = |column: &str| {
                    label.map_or_else(|| column.to_owned(), |label| joined(label, column))
                };
                let mut id = with(&column);
                let mut n = 2;
                while !free(&id, &taken) {
                    id = with(&format!("{column}-{n}"));
                    n += 1;
                }
                id
            };
            taken.insert(id.clone());
            Proposal {
                id,
                anchor,
                builder: variable.slug.clone(),
                label: variable.label.clone(),
            }
        })
        .collect()
}

/// Whether the ledger takes `id` as a new one: `slugify` gives `class`, which is none.
fn free(id: &str, taken: &BTreeSet<String>) -> bool {
    reg_core::is_slug(id) && !taken.contains(id)
}

/// The slug of `label` without its unit parentheticals; `None` when nothing is left.
fn label_slug(label: &str, variable: &Variable) -> Option<String> {
    let unit = variable
        .texts
        .iter()
        .filter_map(|run| run.unit.as_deref())
        .map(str::to_lowercase)
        .collect::<BTreeSet<_>>();
    let mut kept = String::new();
    let mut rest = label;
    while let Some((before, after)) = rest.split_once('(') {
        let Some((inside, after)) = after.split_once(')') else {
            break;
        };
        kept += before;
        let folded = inside.trim().to_lowercase();
        if !UNITS.contains(&folded.as_str()) && !unit.contains(&folded) {
            kept = kept + "(" + inside + ")";
        }
        rest = after;
    }
    kept += rest;
    // simplify: `slugify` folds the accents of Swedish text, not all of NFKD; take
    // unicode-normalization when a provider's labels hold other letters.
    kept.chars()
        .any(char::is_alphanumeric)
        .then(|| slugify(&kept))
}

/// `<label>-<column>` within the limit, the label cut at a hyphen and the column whole.
fn joined(label: &str, column: &str) -> String {
    let mut label = label;
    while label.len() + 1 + column.len() > LIMIT {
        let Some((head, _)) = label.rsplit_once('-') else {
            return column.to_owned();
        };
        label = head;
    }
    format!("{label}-{column}")
}

/// The variable's newest column that an anchor names alone, as (anchor, column); where
/// none does, its newest column.
fn anchor(resolved: &Resolved, variable: usize) -> (Option<String>, String) {
    let mut own = resolved
        .occurrences
        .iter()
        .filter(|o| o.variable == Some(variable) && !o.occurrence.column.is_empty())
        .collect::<Vec<_>>();
    own.sort_by_key(|o| {
        (
            std::cmp::Reverse(o.period.clone()),
            &o.occurrence.table,
            &o.occurrence.column,
        )
    });
    // simplify: one scan of the register per candidate anchor; index the spellings when
    // a register with thousands of unnamed variables is minted.
    for o in &own {
        let table = &resolved.tables[o.table].table.table;
        let column = &o.occurrence.column;
        let at = if table.is_empty() {
            column.clone()
        } else {
            format!("{table}: {column}")
        };
        let key = &o.occurrence.source_key;
        let day = o.period.as_ref().map(|p| &p.0);
        let dated = day.map(|day| [format!("{at} @ {day}"), format!("{at} # {key} @ {day}")]);
        let candidates = [at.clone(), format!("{at} # {key}")]
            .into_iter()
            .chain(dated.into_iter().flatten());
        for candidate in candidates {
            if names_alone(resolved, &candidate, variable) {
                return (Some(candidate), column.clone());
            }
        }
    }
    let column = own.first().map(|o| o.occurrence.column.clone());
    (None, column.unwrap_or_default())
}

/// Whether the ledger would read `anchor` and reach `variable` and no other.
fn names_alone(resolved: &Resolved, anchor: &str, variable: usize) -> bool {
    let probe = Ledger {
        variables: BTreeMap::from([("probe".to_owned(), vec![anchor.to_owned()])]),
        ..Ledger::default()
    };
    anchor_targets(&resolved.occurrences, &resolved.tables, &probe).is_ok_and(|targets| {
        let reached = targets
            .into_values()
            .flatten()
            .filter_map(|i| resolved.occurrences[i].variable)
            .collect::<BTreeSet<_>>();
        reached == BTreeSet::from([variable])
    })
}
