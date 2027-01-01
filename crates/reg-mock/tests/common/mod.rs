//! The fixtures with the current versions, and the project hashes that change with
//! them, filled in.

#[path = "../../../reg-core/tests/common/versions.rs"]
pub mod versions;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use reg_core::project::{ProjectData, project_hash};

/// A copy of `tests/fixtures` with every token filled in, made once per test binary.
pub fn fixtures() -> &'static Path {
    static COPY: OnceLock<PathBuf> = OnceLock::new();
    COPY.get_or_init(|| {
        let to = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("fixtures")
            .join(env!("CARGO_CRATE_NAME"));
        let _ = fs::remove_dir_all(&to);
        copy(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"),
            &to,
        );
        to
    })
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("a directory");
    for entry in fs::read_dir(from).expect("the fixtures") {
        let path = entry.expect("a fixture").path();
        let target = to.join(path.file_name().expect("a name"));
        // A fixture's link stays a link: `codes_from` refuses one leaving its folder.
        #[cfg(unix)]
        if path.is_symlink() {
            let points_at = fs::read_link(&path).expect("a link");
            std::os::unix::fs::symlink(points_at, target).expect("a link copy");
            continue;
        }
        if path.is_dir() {
            copy(&path, &target);
        } else if path.extension().is_some_and(|e| e == "json") {
            let text = fs::read_to_string(&path).expect("a JSON fixture");
            fs::write(target, fill_hash(versions::stamp(&text), from)).expect("a copy");
        } else {
            fs::copy(&path, target).expect("a copy");
        }
    }
}

/// A saved answer's `"@project_hash:<project file, from the answer's folder>"` filled in
/// with that project's hash, which `reg-mock` holds against the project it compiles.
fn fill_hash(text: String, folder: &Path) -> String {
    let Some((head, rest)) = text.split_once("@project_hash:") else {
        return text;
    };
    let (file, tail) = rest.split_once('"').expect("a closed string");
    let project = fs::read_to_string(folder.join(file)).expect("the answer's project");
    let project = serde_json::from_str(&versions::stamp(&project)).expect("JSON");
    let project = ProjectData::from_value(&project).expect("a project");
    format!("{head}{}\"{tail}", project_hash(&project))
}
