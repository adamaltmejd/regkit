//! The fixtures with the current versions filled in.

#[path = "../../../reg-core/tests/common/versions.rs"]
pub mod versions;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// A copy of `tests/fixtures` with every version token filled in, made once per test
/// binary.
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
            fs::write(target, versions::stamp(&text)).expect("a copy");
        } else {
            fs::copy(&path, target).expect("a copy");
        }
    }
}
