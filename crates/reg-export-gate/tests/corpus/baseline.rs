//! A case's approved export (`reg_export_gate/DESIGN.md`, "Case corpus").

use std::path::Path;

use reg_export_gate::{Baseline, RECEIPT, Source, export_gate};
use serde_json::{Value, json};

use crate::{SOURCE, materialize, sha256};

/// The case's approved export in `baseline/`, beside the case's output, so the
/// two runs share one diagnostics folder and a refused case shows that no
/// earlier review is left there. It is its `candidate` passed through this gate
/// (under its own `schema` and `policy`, else the case's), or its ready-made
/// `export` beside its `receipt`, as a gate with another table file sealed it.
/// `tamper` names a file that then gets one byte more. Hashes differ between
/// the gates, so the receipt named is the one written here.
pub(crate) fn make_baseline(
    root: &Path,
    case_dir: &Path,
    spec: &Value,
    schema: Option<&Path>,
    policy: Option<&Path>,
) -> Baseline {
    let folder = root.join("baseline");
    if let Some(files) = spec.get("export").and_then(Value::as_object) {
        materialize::materialize(&folder, files);
        let mut receipt = spec["receipt"].clone();
        receipt["files"] = files
            .keys()
            .map(|name| {
                let bytes = std::fs::read(folder.join(name)).expect("a baseline file");
                json!({ "name": name, "sha256": sha256(&bytes) })
            })
            .collect();
        std::fs::write(folder.join(RECEIPT), receipt.to_string()).expect("a receipt");
    } else {
        let path = |key: &str| spec[key].as_str().map(|p| case_dir.join(p));
        let (own_schema, own_policy) = (path("schema"), path("policy"));
        let staging = root.join("baseline-staging");
        materialize::materialize(
            &staging,
            spec["candidate"].as_object().expect("a baseline candidate"),
        );
        let passed = export_gate(
            &staging,
            &folder,
            own_schema.as_deref().or(schema),
            own_policy.as_deref().or(policy),
            &Source::Commit(SOURCE.to_owned()),
            None,
        );
        assert!(
            passed.is_ok(),
            "the baseline candidate is refused: {passed:?}"
        );
    }
    let receipt = sha256(&std::fs::read(folder.join(RECEIPT)).expect("a receipt"));
    if let Some(file) = spec["tamper"].as_str() {
        let mut bytes = std::fs::read(folder.join(file)).expect("a baseline file");
        bytes.push(0);
        std::fs::write(folder.join(file), bytes).expect("tampered");
    }
    Baseline { folder, receipt }
}
