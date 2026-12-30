//! `mint REGISTER…`: ledger lines proposed for the variables without an id, on stdout.
//! It reads the registers as `--alone` does and writes nothing.

use std::fmt::Write as _;

use crate::error::Result;
use crate::{Args, Manifest, curation, narrow, read_all, retired, split_frames};

pub(crate) fn run(args: &Args) -> Result<()> {
    let retired = retired::load(&args.curation)?;
    let mut statements = reg_readers::curation::load(&args.curation)?;
    let mut manifest: Manifest = reg_readers::config(&args.curation.join("inputs.toml"))?;
    let alone = narrow(args, &mut manifest, &mut statements, &retired)?.expect("mint runs alone");
    let mut applied = curation::run(
        &args.curation,
        &retired,
        &statements,
        &mut || Ok(split_frames(read_all(args, &manifest, Some(&alone))?).1),
        curation::Locking::Check,
        None,
        true,
    )?;
    // A skipped statement can change which columns are one variable.
    if !applied.refusals.is_empty() {
        let refused = applied
            .refusals
            .iter()
            .map(|r| r.message.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        return Err(format!(
            "{refused}\nno id is proposed while a statement is refused: fix it or renew its lock (lock --alone)"
        )
        .into());
    }
    let resolved = match applied.resolved.take() {
        Some(resolved) => resolved,
        None => curation::resolve_catalog(&args.curation, &retired, &applied.records, &applied)?,
    };
    for register in resolved {
        let (provider, handle) = (&register.register.provider, &register.register.register);
        if !alone.named(provider, handle) {
            continue;
        }
        let ledger = curation::ledger(&args.curation, provider, handle, &retired)?;
        let ledger_file = crate::ledger_path(&args.curation, provider, handle);
        print!(
            "{}",
            lines(
                &format!("{provider}/{handle}"),
                &ledger_file.display().to_string(),
                &reg_resolve::propose_ids(&register, &ledger),
                &register.report.split_ids,
            )
        );
    }
    Ok(())
}

/// One register's proposals as TOML: a line for `[variables]` each, the rest as comments.
fn lines(
    register: &str,
    ledger: &str,
    proposals: &[reg_resolve::Proposal],
    split_ids: &[String],
) -> String {
    let quoted = |text: &str| toml::Value::String(text.to_owned()).to_string();
    let mut out = if proposals.is_empty() {
        format!("# {register}: every variable has an id.\n")
    } else {
        format!(
            "# {register}: ids proposed by the label-slug rule. Nothing is written: check each and\n\
             # add it under [variables] of {ledger}\n"
        )
    };
    for proposal in proposals {
        let (id, label, builder) = (&proposal.id, &proposal.label, &proposal.builder);
        match &proposal.anchor {
            Some(anchor) => writeln!(
                out,
                "{} = [{}]  # label {label:?}; until then the build has {builder}",
                quoted(id),
                quoted(anchor)
            ),
            None => writeln!(
                out,
                "# {id}: no anchor names only this variable (label {label:?}): write one by hand"
            ),
        }
        .expect("write to String");
    }
    for id in split_ids {
        writeln!(
            out,
            "# The id {id} reaches more than one variable: narrow its anchor by hand."
        )
        .expect("write to String");
    }
    out
}
