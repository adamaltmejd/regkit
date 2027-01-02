//! `--alone`: a run that reads and curates the named registers and those their statements
//! name, without the rest of the corpus (`crates/DESIGN.md`, "One register alone").

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use reg_frame::statement::{AssertFact, Statement};
use reg_readers::curation::LocatedStatement;

use crate::error::Result;

/// The checks across registers that a full build makes and a run alone cannot.
pub(crate) const NOT_CHECKED: &str = "--alone does not check, and a full build does: unused \
    text_cleaning and drop_quality_notes entries, unused classification sentinel codes, and \
    conflicts with registers not read (shared code lists, classification versions, source \
    links, public names)";

/// (provider, handle).
type Register = (String, String);

pub(crate) struct Alone {
    named: BTreeSet<Register>,
    /// The named registers and every register they need.
    read: BTreeSet<Register>,
}

impl Alone {
    /// `arguments` are `provider/register` or a handle alone, as `lock` takes them.
    pub(crate) fn new(
        root: &Path,
        arguments: &[String],
        statements: &[LocatedStatement],
        retired: &[crate::retired::Retired],
    ) -> Result<Self> {
        let directories = reg_readers::curation::registers(root)?
            .into_iter()
            .map(|(provider, register, _)| (provider, register))
            .collect::<BTreeSet<_>>();
        let mut named = BTreeSet::new();
        for name in arguments {
            if let Some((provider, register)) = name.split_once('/') {
                named.insert((provider.to_owned(), register.to_owned()));
                continue;
            }
            let found = directories
                .iter()
                .filter(|(_, register)| register == name)
                .cloned()
                .collect::<Vec<_>>();
            if found.is_empty() {
                return Err(format!("unknown curation register {name:?}").into());
            }
            named.extend(found);
        }
        // Public ids name other registers; the maps are each provider's public names.
        let mut publics = BTreeMap::<String, BTreeMap<String, String>>::new();
        let mut read = named.clone();
        let mut pending = read.iter().cloned().collect::<Vec<_>>();
        while let Some((provider, register)) = pending.pop() {
            let own = statements
                .iter()
                .filter(|s| s.provider == provider && s.register == register);
            for statement in own {
                let object = match &statement.statement {
                    Statement::Link { object, .. } => Some(object),
                    Statement::Set { fields, .. } => fields.classification.as_ref(),
                    Statement::Assert { .. } => None,
                };
                let needed = match object.and_then(|o| o.parse::<reg_core::Fqid>().ok()) {
                    Some(
                        reg_core::Fqid::Register {
                            provider,
                            register: public,
                        }
                        | reg_core::Fqid::Variable {
                            provider,
                            register: public,
                            ..
                        },
                    ) => {
                        if !publics.contains_key(&provider) {
                            let mut handles = BTreeMap::new();
                            for (p, handle) in &directories {
                                if *p == provider {
                                    let ledger = crate::curation::ledger(root, p, handle, retired)?;
                                    handles.insert(
                                        ledger.public_name(handle).to_owned(),
                                        handle.clone(),
                                    );
                                }
                            }
                            publics.insert(provider.clone(), handles);
                        }
                        // A register without a curation directory is public by its handle.
                        let handle = publics[&provider].get(&public).cloned().unwrap_or(public);
                        vec![(provider, handle)]
                    }
                    // A version a register asserts is defined nowhere else, and states
                    // facts of its whole family.
                    Some(
                        reg_core::Fqid::ClassVersion { family, .. }
                        | reg_core::Fqid::Classification {
                            classification: family,
                        },
                    ) => statements
                        .iter()
                        .filter(|s| {
                            matches!(&s.statement, Statement::Assert {
                                fact: AssertFact::ClassificationVersion { family: f, .. },
                                ..
                            } if *f == family)
                        })
                        .map(|s| (s.provider.clone(), s.register.clone()))
                        .collect(),
                    _ => Vec::new(),
                };
                for register in needed {
                    if read.insert(register.clone()) {
                        pending.push(register);
                    }
                }
            }
        }
        Ok(Self { named, read })
    }

    pub(crate) fn named(&self, provider: &str, register: &str) -> bool {
        self.named
            .contains(&(provider.to_owned(), register.to_owned()))
    }

    /// Keeps the statements and inputs the run needs, and says what it leaves out.
    pub(crate) fn narrow(
        &self,
        statements: &mut Vec<LocatedStatement>,
        inputs: &mut Vec<reg_readers::Input>,
    ) {
        statements.retain(|s| {
            self.read
                .contains(&(s.provider.clone(), s.register.clone()))
        });
        // An input of no provider (classifications, private evidence) is every register's.
        inputs.retain(|input| {
            input.provider.as_ref().is_none_or(|provider| {
                self.read.iter().any(|(p, register)| {
                    p == provider && input.register.as_ref().is_none_or(|r| r == register)
                })
            })
        });
        let registers = self
            .read
            .iter()
            .map(|(p, r)| format!("{p}/{r}"))
            .collect::<Vec<_>>();
        let inputs = inputs.iter().map(|i| i.name.as_str()).collect::<Vec<_>>();
        eprintln!(
            "reg-build: --alone: registers {}; inputs {}",
            registers.join(", "),
            inputs.join(", ")
        );
        eprintln!("reg-build: {NOT_CHECKED}");
    }

    /// Drops the other registers' records, which a provider's input also holds.
    pub(crate) fn keep(&self, outputs: &mut [reg_readers::ReadOutput]) -> Result<()> {
        let mut stated = BTreeSet::new();
        for output in outputs {
            output.frame.records.retain(|record| {
                let Some((provider, register, _)) = crate::curation::coordinates(record) else {
                    return true;
                };
                let register = (provider.clone(), register.clone());
                let keep = self.read.contains(&register);
                if keep {
                    stated.insert(register);
                }
                keep
            });
        }
        if let Some((provider, register)) = self.named.difference(&stated).next() {
            return Err(format!("{provider}/{register}: no input states this register").into());
        }
        Ok(())
    }
}
