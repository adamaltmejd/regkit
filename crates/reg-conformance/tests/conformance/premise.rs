//! What a premise lock holds (`cases/lock`): what reopens a statement, and what does not.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use reg_conformance::{cases, copy_tree, repo};
use reg_core::sha256_hex;
use serde_json::Value;

use crate::common::cli::curated;
use crate::common::read_json;
use crate::common::steward::{edit, read, write};
use crate::lock::{curation_copy, membership_case, report_details, scratch};

#[test]
// One scenario, read top to bottom: its steps share the artifact they mutate.
#[allow(clippy::too_many_lines)]
fn variable_premise_tracks_matches_not_occurrence_fields() {
    // Regression: variable metadata locks occurrence/container field values, or keeps
    // only a match count and misses a column replaced by another key. A membership row
    // pins its columns by catalog table, source key and spelling alone (maintainer,
    // 2027-01-02): a new year of a known column, in another letter case, must not reopen
    // it, while the text setters beside it still do. Source overlays and expected JSON
    // supply the allowed field drift, matched-row counts and the located refusal.
    let dir = scratch("variable-premise");
    let (fixture, overlay, curation, expectations) = membership_case(dir.path());
    let expected = &expectations["variable_premise"];
    let statements = curation.join("registers/demo/r/curation.toml");
    fs::copy(overlay.join("variable-level.toml"), &statements).unwrap();
    let inputs = dir.path().join("inputs");
    copy_tree(&fixture.join("inputs"), &inputs).unwrap();
    let source = inputs.join("frame/registers.jsonl");
    let report = dir.path().join("report.json");
    let catalog = dir.path().join("catalog.db");
    let set_source = |from: &Path| {
        fs::copy(from, &source).unwrap();
    };
    let lock = || curated("lock", &inputs, &curation, &[]);
    let build = || {
        let _ = fs::remove_file(&catalog);
        curated(
            "build",
            &inputs,
            &curation,
            &[
                "--release".as_ref(),
                "--out".as_ref(),
                catalog.as_os_str(),
                "--report".as_ref(),
                report.as_os_str(),
            ],
        )
    };
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let premise = format!(
        "{}: {}:",
        text(&expected["location"]),
        text(&expected["code"])
    );
    set_source(&overlay.join("container-baseline.jsonl"));
    lock().ok();
    set_source(&overlay.join("containers-changed.jsonl"));
    build().ok();
    set_source(&overlay.join("fields-changed.jsonl"));
    build().ok();
    let count = &expected["original_count"];
    let row = format!(
        "{}: {}:",
        text(&expected["membership_location"]),
        text(&expected["code"])
    );
    set_source(&overlay.join("new-year.jsonl"));
    build().refused(&[]);
    let details = report_details(&report);
    let counts = format!(
        "old count {count}, new count {}",
        expected["new_year_count"]
    );
    assert!(
        details.contains(&premise) && details.contains(&counts),
        "{details}"
    );
    assert!(!details.contains(&row), "the row reopened: {details}");
    for (from, new_count) in [
        (overlay.join("match-replaced.jsonl"), count),
        (
            fixture.join("grown/frame/registers.jsonl"),
            &expected["grown_count"],
        ),
    ] {
        set_source(&from);
        build().refused(&[]);
        let details = report_details(&report);
        for needle in [
            premise.clone(),
            row.clone(),
            text(&expected["subject"]),
            format!("old count {count}, new count {new_count}"),
        ] {
            assert!(details.contains(&needle), "no {needle:?} in: {details}");
        }
    }

    // Regression: shared dependencies cannot be read back, or a changed shared
    // container is not a located stale premise of each statement that reads it. The two occurrence setters share the register, table and
    // release described by the source overlays.
    let expected = &expectations["shared_objects"];
    set_source(&overlay.join("container-baseline.jsonl"));
    fs::copy(overlay.join("shared-objects.toml"), &statements).unwrap();
    lock().ok();
    let lock_path = curation.join("registers/demo/r/curation.lock");
    let original_lock = fs::read(&lock_path).unwrap();
    lock().ok();
    assert_eq!(fs::read(&lock_path).unwrap(), original_lock, "relock moved");
    build().ok();

    // Regression: corrupt content-addressed maps are accepted as reviewed facts.
    // Renaming a key and removing an object exercise separate integrity failures.
    let invalid = format!("{}: invalid premise lock:", lock_path.display());
    for (change, code) in expected["object_refusals"].as_object().unwrap() {
        let mut tampered: Value = serde_json::from_slice(&original_lock).unwrap();
        let objects = tampered["objects"].as_object_mut().unwrap();
        let key = objects.keys().next().unwrap().clone();
        let value = objects.remove(&key).unwrap();
        if change == "digest" {
            objects.insert("0".repeat(64), value);
        }
        write(&lock_path, &tampered.to_string()).unwrap();
        build().refused(&[&invalid, code.as_str().unwrap(), "run reg-build lock"]);
    }
    fs::write(&lock_path, &original_lock).unwrap();

    // Regression: the reader takes whichever parts it finds, so a split lock short of an
    // empty part passes as reviewed. The allowed twin is the same records in all 16.
    let whole: Value = serde_json::from_slice(&original_lock).unwrap();
    fs::remove_file(&lock_path).unwrap();
    let mut empty = None;
    for digit in "0123456789abcdef".chars() {
        let records = |map: &str| {
            whole[map]
                .as_object()
                .unwrap()
                .iter()
                .filter(|(key, _)| key.starts_with(digit))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<serde_json::Map<_, _>>()
        };
        let (objects, statements) = (records("objects"), records("statements"));
        let name = format!("curation.{digit}.lock");
        if objects.is_empty() && statements.is_empty() {
            empty = Some(name.clone());
        }
        let part = serde_json::json!({"objects": objects, "statements": statements, "version": 5});
        write(&lock_path.with_file_name(name), &part.to_string()).unwrap();
    }
    build().ok();
    let empty = empty.expect("a part without records");
    fs::remove_file(lock_path.with_file_name(&empty)).unwrap();
    build().refused(&[&empty, "run reg-build lock"]);
    lock().ok();
    build().ok();

    set_source(&overlay.join("containers-changed.jsonl"));
    build().refused(&[]);
    let details = report_details(&report);
    let code = text(&expected["code"]);
    for location in expected["locations"].as_array().unwrap() {
        let located = format!("{}: {code}:", text(location));
        assert!(details.contains(&located), "no {located:?} in: {details}");
    }
    // Regression: an older lock version is silently accepted rather than requiring a
    // re-lock. These deliberately obsolete inputs exercise the version gate.
    let mut obsolete = read_json(&overlay.join("v1.lock")).unwrap();
    for version in [1, 2, 3, 4] {
        obsolete["version"] = version.into();
        write(&lock_path, &obsolete.to_string()).unwrap();
        build().refused(&[
            &format!("unsupported premise lock version {version}"),
            "run reg-build lock",
        ]);
    }
}

#[test]
fn unrelated_code_list_uses_keep_the_premise() {
    // Regression (#2471): the stored premise of a statement that reads a code list keeps
    // which inputs state that list and the names they give it, or a classification's
    // authoring line, so another input stating the same items (`another.csv`, sorting
    // before the reviewed sources) or an entry inserted above in classifications.toml
    // refuses the release build with premise-changed.
    let fixture = cases().join("fixtures/classification-pins");
    let dir = scratch("unrelated-uses");
    let curation = curation_copy(&fixture, dir.path());
    let inputs = dir.path().join("inputs");
    copy_tree(&fixture.join("inputs"), &inputs).unwrap();
    let statements = curation.join("registers/demo/pins/curation.toml");
    let coded = read(&cases().join("lock/unrelated-uses/coded.toml")).unwrap();
    write(&statements, &(read(&statements).unwrap() + &coded)).unwrap();
    curated("lock", &inputs, &curation, &[]).ok();

    fs::copy(
        inputs.join("codes/kind.csv"),
        inputs.join("codes/another.csv"),
    )
    .unwrap();
    let classifications = curation.join("classifications.toml");
    let shifted = format!("# Inserted above.\n{}", read(&classifications).unwrap());
    write(&classifications, &shifted).unwrap();
    let catalog = dir.path().join("catalog.db");
    curated(
        "build",
        &inputs,
        &curation,
        &["--release".as_ref(), "--out".as_ref(), catalog.as_os_str()],
    )
    .ok();
}

#[test]
fn premise_ignores_a_rows_place_and_sees_its_values() {
    // A lock that records where a row stands in its input reopens every statement below an
    // inserted row; one that records too little passes a changed checked value, a changed
    // type among a column-year's disagreeing rows, or a provider text that a variable's
    // curated description replaced, alone or beside another field, or that sits under a
    // member of a described set.
    let case = cases().join("lock/premise-rows");
    let expected = read_json(&case.join("expected.json")).unwrap();
    let fixture = cases().join("release-ids");
    let dir = scratch("premise-rows");
    let curation = curation_copy(&fixture, dir.path());
    fs::copy(
        case.join("curation.toml"),
        curation.join("registers/demo/r/curation.toml"),
    )
    .unwrap();
    let inputs = dir.path().join("inputs");
    copy_tree(&fixture.join("inputs"), &inputs).unwrap();
    let source = inputs.join("frame/registers.jsonl");
    let column = r#""table":"t","column":"X","source_key":"x","label":"X""#;
    // Rows of this column-year disagree on the type: the first one's stands.
    let types = r#""dtype":"char","conflicts":["dtype"],"row_values":{"dtype":["char","int"]}"#;
    edit(&source, column, &format!("{column},{types}"), false).unwrap();
    curated("lock", &inputs, &curation, &[]).ok();
    let locked = read(&source).unwrap();

    // A code list nothing reads: every row below it moves down, and no variable changes.
    let above = r#"{"kind":"value_set","items":[{"code":"1","label":"Ja"}],"names":["unused"]}"#;
    let first = r#"{"kind":"register","provider":"demo","register":"r","name":"Register"}"#;
    edit(&source, first, &format!("{first}\n{above}"), false).unwrap();
    let catalog = dir.path().join("catalog.db");
    let report = dir.path().join("report.json");
    let release = || {
        let _ = fs::remove_file(&catalog);
        curated(
            "build",
            &inputs,
            &curation,
            &[
                "--release".as_ref(),
                "--out".as_ref(),
                catalog.as_os_str(),
                "--report".as_ref(),
                report.as_os_str(),
            ],
        )
    };
    release().ok();

    for (change, from, to) in [
        ("type_changed", r#""dtype":"char""#, r#""dtype":"int""#),
        (
            "losing_type_changed",
            r#"["char","int"]"#,
            r#"["char","date"]"#,
        ),
        (
            "mixed_setter_definition_reworded",
            r#""source_key":"y","label":"X""#,
            r#""source_key":"y","label":"X","definition":"Other income before tax.""#,
        ),
        (
            "definition_reworded",
            r#""dtype":"char""#,
            r#""dtype":"char","definition":"Income before tax.""#,
        ),
    ] {
        write(&source, &locked).unwrap();
        edit(&source, from, to, false).unwrap();
        release().refused(&["build refused"]);
        let details = report_details(&report);
        for want in expected[change].as_array().unwrap() {
            assert!(details.contains(want.as_str().unwrap()), "{details}");
        }
    }
}

#[test]
fn losing_scb_row_values_reach_the_premise_cleaned() {
    // The SCB reader publishes the first row's label and type of a column-year. A reader
    // that drops the other rows' values passes a changed one, and a cleaning pass that
    // skips a losing label writes a listed text into a public lock.
    let fixture = repo().join("crates/reg-build/fixture");
    let dir = scratch("losing-row-values");
    let curation = curation_copy(&fixture, dir.path());
    let (inputs, assets, export) = (
        dir.path().join("inputs"),
        dir.path().join("assets"),
        dir.path().join("scb-export"),
    );
    copy_tree(&fixture.join("inputs"), &inputs).unwrap();
    copy_tree(&fixture.join("assets"), &assets).unwrap();
    copy_tree(&fixture.join("scb-export"), &export).unwrap();
    let register = curation.join("registers/demo/r900");
    fs::create_dir_all(&register).unwrap();
    write(
        &register.join("curation.toml"),
        "[[statement]]\nkind = \"set\"\nsubject = \"personer: Alder\"\n\
         fields = { type = \"decimal\" }\nevidence = \"Stored with decimals.\"\n",
    )
    .unwrap();
    write(
        &inputs.join("text-cleaning.toml"),
        "[[clean]]\ntext = \"Ålder (Anna Andersson)\"\nreplacement = \"Ålder (rensad)\"\n",
    )
    .unwrap();
    let manifest = curation.join("inputs.toml");
    let original = read(&manifest).unwrap().replacen(
        "repo = ",
        "text_cleaning = \"text-cleaning.toml\"\nrepo = ",
        1,
    );

    // One of the column-year's four rows disagrees on the label and the type.
    let table = export.join("MonaMetaPlusReg.csv");
    let delivered = read(&table).unwrap();
    let pack = |losing_type: &str| {
        let rows = delivered
            .lines()
            .map(|row| {
                if row.starts_with("24|") {
                    row.replace("|Ålder|", "|Ålder (Anna Andersson)|")
                        .replace("|Alder|int|", &format!("|Alder|{losing_type}|"))
                } else {
                    row.to_owned()
                }
            })
            .collect::<Vec<_>>();
        write(&table, &(rows.join("\n") + "\n")).unwrap();
        let archive = xtask::scb_fixture::archive(&export).unwrap();
        fs::write(assets.join("fixture/scb.zip"), &archive).unwrap();
        let pinned = original
            .lines()
            .map(|line| {
                if line.starts_with("sha256 = ") {
                    format!("sha256 = \"{}\"", sha256_hex(&archive))
                } else {
                    line.to_owned()
                }
            })
            .collect::<Vec<_>>();
        write(&manifest, &(pinned.join("\n") + "\n")).unwrap();
    };
    pack("char");
    let with_assets: [&OsStr; 2] = ["--assets".as_ref(), assets.as_os_str()];
    curated("lock", &inputs, &curation, &with_assets).ok();
    let lock = read(&register.join("curation.lock")).unwrap();
    assert!(lock.contains("Ålder (rensad)"), "{lock}");
    assert!(!lock.contains("Anna Andersson"), "{lock}");

    pack("date");
    let (catalog, report) = (
        dir.path().join("catalog.db"),
        dir.path().join("report.json"),
    );
    let mut args = with_assets.to_vec();
    args.extend([
        "--out".as_ref(),
        catalog.as_os_str(),
        "--report".as_ref(),
        report.as_os_str(),
    ]);
    curated("build", &inputs, &curation, &args).ok();
    let warnings = read_json(&report).unwrap()["warnings"].to_string();
    assert!(
        warnings.contains("premise-changed") && warnings.contains("row_types/0"),
        "{warnings}"
    );
}

/// Register `r`'s lock in `curation`, if it has one.
fn register_lock(curation: &Path, r: &str) -> Option<Vec<u8>> {
    fs::read(curation.join(format!("registers/demo/{r}/curation.lock"))).ok()
}

#[test]
// One scenario, read top to bottom: its steps share the curation they rewrite.
#[allow(clippy::too_many_lines)]
fn build_lock_writes_only_the_named_registers() {
    // Regression: `build --lock` records by one switch for the whole run, so a register it
    // does not name is no longer checked and its stale premise enters the catalog; or it
    // writes a lock although a named register has a refused statement; or its locks or
    // catalog drift from `lock` then `build`; or `--strict` lets through what `--release`
    // refuses. The expected bytes and refusals are the two steps'.
    let fixture = cases().join("build-report");
    let dir = scratch("build-lock");
    let inputs = dir.path().join("inputs");
    copy_tree(&fixture.join("inputs"), &inputs).unwrap();
    let two_steps = curation_copy(&fixture, &dir.path().join("two"));
    let one_pass = curation_copy(&fixture, &dir.path().join("one"));
    let catalog = dir.path().join("catalog.db");
    let build = |curation: &Path, extra: &[&str]| {
        let _ = fs::remove_file(&catalog);
        let mut args = vec![OsStr::new("--out"), catalog.as_os_str()];
        args.extend(extra.iter().map(OsStr::new));
        curated("build", &inputs, curation, &args)
    };

    curated("lock", &inputs, &two_steps, &[]).ok();
    build(&two_steps, &[]).ok();
    let expected = fs::read(&catalog).unwrap();
    build(&one_pass, &["--lock"]).ok();
    for r in ["a", "b"] {
        assert_eq!(register_lock(&one_pass, r), register_lock(&two_steps, r));
    }
    assert!(
        fs::read(&catalog).unwrap() == expected,
        "catalog bytes differ"
    );

    // `b`'s reviewed premise goes stale: the source rewords the label its statement replaces.
    let reviewed = register_lock(&one_pass, "b");
    let source = inputs.join("frame/registers.jsonl");
    let row = r#""register":"b","table":"t","column":"Fresh","source_key":"fresh","label":"#;
    edit(
        &source,
        &format!(r#"{row}"Fresh""#),
        &format!(r#"{row}"Reworded""#),
        false,
    )
    .unwrap();
    let ran = build(&one_pass, &["--lock", "demo/a"]).ok();
    for needle in [
        "demo/b/curation.toml:1: premise-changed",
        "(statement skipped)",
    ] {
        assert!(ran.stderr.contains(needle), "{}", ran.stderr);
    }
    assert_eq!(register_lock(&one_pass, "b"), reviewed);

    // `--strict` refuses here what `--release` refuses after `lock`: `b`'s skipped
    // statement and both ledgers' faults.
    let report = dir.path().join("report.json");
    let refusals = |curation: &Path, flags: &[&str]| {
        let mut args = flags.to_vec();
        args.extend(["--report", report.to_str().unwrap()]);
        build(curation, &args).refused(&[]);
        assert!(!catalog.exists(), "a refused run wrote a catalog");
        let found = read_json(&report).unwrap()["refusals"].to_string();
        found.replace(curation.to_str().unwrap(), "")
    };
    curated("lock", &inputs, &two_steps, &["a".as_ref()]).ok();
    assert_eq!(
        refusals(&one_pass, &["--lock", "a", "--strict"]),
        refusals(&two_steps, &["--release"])
    );

    // A named register with a refused statement: nothing is written, for it or another.
    let refused = one_pass.join("registers/demo/a/curation.toml");
    let valid = read(&refused).unwrap();
    edit(&refused, "t: Fresh", "t: Nowhere", false).unwrap();
    let locks = ["a", "b"].map(|r| register_lock(&one_pass, r));
    build(&one_pass, &["--lock", "a", "b"]).refused(&["demo/a/curation.toml:1: empty match"]);
    assert_eq!(["a", "b"].map(|r| register_lock(&one_pass, r)), locks);
    assert!(!catalog.exists(), "a refused run wrote a catalog");

    // The same refusal in a register the run does not name is skipped, and `b` is written.
    build(&one_pass, &["--lock", "b"]).ok();
    assert_eq!(register_lock(&one_pass, "a"), locks[0]);
    assert_ne!(register_lock(&one_pass, "b"), reviewed);

    write(&refused, &valid).unwrap();
    build(&one_pass, &["--release", "--lock"]).refused(&["--release takes no --lock"]);
}

#[test]
fn a_register_alone_locks_as_the_full_run_does() {
    // Regression: `--alone` leaves out a register that a link names (here by its public
    // name), or that register's curation, so the named register's lock differs from the
    // full run's; or it reads another provider's input, curates an unrelated register, or
    // refuses the list entries that only an unread input uses. The expected bytes are the
    // full run's.
    let fixture = cases().join("lock/alone");
    let dir = scratch("alone");
    let curation = curation_copy(&fixture, dir.path());
    let inputs = dir.path().join("inputs");
    copy_tree(&fixture.join("inputs"), &inputs).unwrap();
    let catalog = dir.path().join("catalog.db");
    let report = dir.path().join("report.json");
    let build = |flags: &[&str]| {
        let mut args = vec![OsStr::new("--out"), catalog.as_os_str()];
        args.extend([OsStr::new("--report"), report.as_os_str()]);
        args.extend(flags.iter().map(OsStr::new));
        curated("build", &inputs, &curation, &args)
    };
    curated("lock", &inputs, &curation, &[]).ok();
    build(&["--release"]).ok();
    let reviewed = ["a", "b", "u"].map(|r| register_lock(&curation, r));

    // The other provider's input is gone, and `u`, which nothing names, is stale.
    fs::remove_dir_all(inputs.join("other")).unwrap();
    let source = inputs.join("demo/registers.jsonl");
    edit(&source, r#""label":"Note""#, r#""label":"Notes""#, false).unwrap();
    fs::remove_file(curation.join("registers/demo/a/curation.lock")).unwrap();
    let alone = ["--alone".as_ref(), "demo/a".as_ref()];
    curated("lock", &inputs, &curation, &alone).ok();
    assert_eq!(
        ["a", "b", "u"].map(|r| register_lock(&curation, r)),
        reviewed
    );

    build(&["--alone", "demo/a", "--strict"]).ok();
    let curated_registers = read_json(&report).unwrap()["registers"].clone();
    let keys = curated_registers
        .as_object()
        .unwrap()
        .keys()
        .collect::<Vec<_>>();
    assert_eq!(keys, ["demo/a", "demo/b"]);
    build(&["--alone", "demo/a", "--release"]).refused(&["--release takes no --alone"]);
}
