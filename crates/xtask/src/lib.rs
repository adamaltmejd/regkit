//! Repository tooling behind `cargo xtask` (alias in `.cargo/config.toml`).
//!
//! The repo-policy lints live in this crate's tests, so `cargo test --workspace` runs
//! them on every change.

pub mod gen_case_folding;
pub mod gh_issue;
pub mod json;
pub mod scb_fixture;
pub mod usage;

pub const USAGE: &str = "usage: cargo xtask gh-issue view <n> [--comments]
       cargo xtask gen-case-folding --source <CaseFolding.txt>
       cargo xtask scb-fixture
       cargo xtask usage volume|top|zero|perf|rollup [...]";
