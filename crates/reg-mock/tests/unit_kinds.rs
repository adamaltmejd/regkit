//! Sources about neither persons nor firms at the `reg-mock compile` + `generate` CLI
//! boundary (`ARCHITECTURE.md`, "Boundaries and oracles"): two sources of one kind number
//! their units alike, in every year, and share no id with an `other` source or with
//! persons; what reads a person or a firm is refused. A list per source, ids drawn per
//! year, or a kind falling back to persons or firms fails here.

mod common;

use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

fn reg_mock(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_reg-mock"))
        .args(args)
        .output()
        .expect("runs reg-mock")
}

/// Compile the fixture's project, entered by hand, so its order answer holds only the
/// project's hash.
fn compile(fixture: &Path, rules: &str, dir: &Path) -> Output {
    let project = fixture.join("project.json");
    let raw: Value =
        serde_json::from_slice(&std::fs::read(&project).expect("fixture")).expect("JSON");
    let checked = reg_core::project::check(&raw).expect("valid project");
    std::fs::create_dir_all(dir.join("answers")).expect("answers dir");
    let order = json!({
        "data": {
            "project": { "project_hash": reg_core::project::project_hash(&checked) },
            "entries": [],
            "findings": [],
            "school_year_tables": [],
            "row_keys": []
        },
        "meta": { "api_version": common::versions::stamp("@api_version"), "generation": "g1" }
    });
    std::fs::write(dir.join("answers/order.json"), order.to_string()).expect("order");
    reg_mock(&[
        "compile",
        "--project",
        project.to_str().unwrap(),
        "--rules",
        fixture.join(rules).to_str().unwrap(),
        "--answers",
        dir.join("answers").to_str().unwrap(),
        "--out",
        dir.join("spec.json").to_str().unwrap(),
    ])
}

#[test]
fn units_of_a_kind_share_ids_across_sources_and_years() {
    let fixture = common::fixtures().join("unit_kinds");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reg-mock-unit-kinds");
    let _ = std::fs::remove_dir_all(&dir);

    let ok = compile(&fixture, "rules.json", &dir.join("ok"));
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let stdout: Value = serde_json::from_slice(&ok.stdout).expect("warnings");
    let warned: BTreeSet<&str> = stdout["warnings"]
        .as_array()
        .expect("warnings")
        .iter()
        .filter(|w| w["code"] == "unit_ids")
        .map(|w| w["at"].as_str().expect("at"))
        .collect();
    assert_eq!(
        warned,
        BTreeSet::from(["/sources/shops", "/sources/staff", "/sources/trees"])
    );

    let out = dir.join("ok/data");
    let generated = reg_mock(&[
        "generate",
        "--spec",
        dir.join("ok/spec.json").to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--persons",
        "1000",
    ]);
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let ids = |file: &str| -> BTreeSet<String> {
        let text = std::fs::read_to_string(out.join(file)).expect("CSV");
        let id = |line: &str| line.split(',').next().unwrap_or(line).to_owned();
        text.lines().skip(1).map(id).collect()
    };
    let shops = ids("shops_2021.csv");
    // One unit per 20 persons.
    assert_eq!(shops.len(), 50);
    assert_eq!(shops, ids("shops_2022.csv"));
    assert_eq!(shops, ids("staff_2021.csv"));
    let trees = ids("trees_2021.csv");
    assert_eq!(trees.len(), 50);
    assert!(trees.is_disjoint(&shops));
    let people = ids("people_2021.csv");
    assert!(people.is_disjoint(&shops) && people.is_disjoint(&trees));

    let refused = compile(&fixture, "rules_refused.json", &dir.join("refused"));
    let stderr = String::from_utf8_lossy(&refused.stderr);
    let refusals: Value = serde_json::from_str(stderr.trim()).expect("refusals");
    let found: BTreeSet<(&str, &str)> = refusals["refusals"]
        .as_array()
        .expect("refusals")
        .iter()
        .map(|r| (r["code"].as_str().unwrap(), r["at"].as_str().unwrap()))
        .collect();
    assert_eq!(
        found,
        BTreeSet::from([
            ("attribute_unit", "people_2021/Extra"),
            ("attribute_unit", "shops_2021/Extra"),
            ("attribute_unit", "shops_2022/Extra"),
            ("key_unit", "/keys/visits"),
        ])
    );
}
