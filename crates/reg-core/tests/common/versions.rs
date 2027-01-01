//! The current versions, which test data names by token (`@project_schema`,
//! `"@manifest_version"`) so that a bump edits `../versions.json` and not every file.
//! A file that pins a version or its refusal holds the literal instead. The table is
//! written by hand, never taken from the code under test. Included by path from the
//! crates whose tests read such data.

use serde_json::{Map, Value};

/// `text` with every token of `versions.json` filled in: a string version where the
/// token stands, also inside escaped JSON, and a number in place of the quoted token.
pub fn stamp(text: &str) -> String {
    let table: Map<String, Value> =
        serde_json::from_str(include_str!("../versions.json")).expect("versions.json");
    table
        .iter()
        .fold(text.to_owned(), |text, (name, version)| match version {
            Value::String(version) => text.replace(&format!("@{name}"), version),
            number => text.replace(&format!("\"@{name}\""), &number.to_string()),
        })
}
