//! A new register from the transcription template (`crates/reg-readers/NEW-PROVIDER.md`):
//! `mint` proposes its ids, and with them the register passes a release's refusals.

use std::ffi::OsStr;
use std::fs;

use reg_conformance::{copy_tree, repo};

use crate::common::cli::curated;
use crate::common::steward::{read, write};
use crate::lock::scratch;

#[test]
fn mint_proposes_the_templates_ids_by_the_label_rule() {
    // Regression: the template drifts from what the reader takes; `mint` proposes an id
    // the written label-slug rule does not give, renames an existing one, or prints an
    // anchor the ledger cannot read. The expected ids are the rule applied by hand:
    // a label alone; a unit parenthetical left out; a shared label with its column;
    // an earlier period's own label; the column where there is no label.
    let dir = scratch("mint");
    let curation = dir.path().join("curation");
    let inputs = dir.path().join("inputs");
    copy_tree(
        &repo().join("crates/reg-readers/template"),
        &inputs.join("demo"),
    )
    .unwrap();
    let table = inputs.join("demo/example.csv");
    let renamed = "persons,BirthMun,Birth municipality,,text,,,,false,false,2018-01-01,2018-12-31\n\
                   persons,BirthMun,Municipality,,text,,,,false,false,2019-01-01,\n";
    write(&table, &(read(&table).unwrap() + renamed)).unwrap();
    fs::create_dir_all(curation.join("registers/demo/example")).unwrap();
    fs::create_dir_all(curation.join("readers")).unwrap();
    fs::copy(
        repo().join("curation/readers/transcription.toml"),
        curation.join("readers/transcription.toml"),
    )
    .unwrap();
    write(
        &curation.join("inputs.toml"),
        "repo = \"fixture\"\ncommit = \"fixture\"\n\n[[provider]]\npid = \"demo\"\nname = \"Demo\"\n\n\
         [[input]]\nname = \"demo\"\nreader = \"transcription\"\npath = \"demo\"\nprovider = \"demo\"\n",
    )
    .unwrap();
    let ledger = curation.join("registers/demo/example/ids.toml");
    write(&ledger, "[variables]\ngender = [\"persons: Sex\"]\n").unwrap();

    let mint = || {
        curated("mint", &inputs, &curation, &["demo/example".as_ref()])
            .ok()
            .stdout
    };
    let proposed = mint();
    let lines = proposed
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect::<Vec<_>>();
    let ids = lines
        .iter()
        .map(|line| line.split_once("  #").unwrap().0)
        .collect::<Vec<_>>();
    assert_eq!(
        ids,
        [
            r#""benefit-type" = ["benefits: Benefit"]"#,
            r#""days" = ["benefits: Days"]"#,
            r#""municipality-paymun" = ["benefits: PayMun"]"#,
            r#""personal-identity-number" = ["benefits: PersonNr"]"#,
            r#""birth-municipality" = ["persons: BirthMun"]"#,
            r#""disposable-income" = ["persons: DispInc"]"#,
            r#""municipality-homemun" = ["persons: HomeMun"]"#,
        ]
    );
    // As the page says, the person number takes its fixed name.
    let pasted = lines
        .join("\n")
        .replace(r#""personal-identity-number""#, r#""personnr""#);
    write(&ledger, &(read(&ledger).unwrap() + &pasted + "\n")).unwrap();
    assert!(mint().contains("every variable has an id"));

    // The page's row-key statement, on that id.
    let statements = curation.join("registers/demo/example/curation.toml");
    write(
        &statements,
        "[[statement]]\nkind = \"set\"\nsubject = \"persons: var:personnr\"\n\
         fields = { row_key = true }\nevidence = \"One row per person.\"\n",
    )
    .unwrap();
    let alone = ["--alone".as_ref(), "demo/example".as_ref()];
    curated("lock", &inputs, &curation, &alone).ok();
    let catalog = dir.path().join("catalog.db");
    let mut args = alone.to_vec();
    args.extend([
        OsStr::new("--strict"),
        OsStr::new("--out"),
        catalog.as_os_str(),
    ]);
    curated("build", &inputs, &curation, &args).ok();
}
