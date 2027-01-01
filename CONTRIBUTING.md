# Contributing

## Setup

Prerequisites: rustup, which installs the **Rust** toolchain `rust-toolchain.toml` pins
(`rustup toolchain install`), [bun](https://bun.sh) for the SPA, and for the gate
`cargo-machete`, `shellcheck`, `wasm-bindgen-cli` (the version in `Cargo.lock`), and for
the `r` step the R and rv versions `scripts/gate.sh` pins.

```bash
git clone https://github.com/adamaltmejd/regkit.git
cd regkit
cargo install cargo-machete --locked
```

## Testing

```bash
cargo test --workspace     # the crates
bash scripts/gate.sh rust  # build, determinism, conformance, release and runner suites
bash scripts/gate.sh all   # everything CI runs; heavy, not needed before a PR
```

Conformance checks on a real artifact run only with
`REG_ARTIFACT_DIR=... cargo test -p reg-conformance --test release` (see
`conformance/README.md`).

There are no git hooks: CI (`ci.yml`) runs the gate on every PR to main, and we merge
only on green (GitHub does not enforce it). Before pushing, run the step for what you
changed, once: `AGENTS.md`, "Lint and test", lists them. An agent runs `all` and `flows`
only with a go (`AGENTS.md`, "Working").

## Linting

```bash
bash scripts/gate.sh lint   # shellcheck
cargo fmt --all             # fix Rust formatting
```

## A new data provider

[`crates/reg-readers/NEW-PROVIDER.md`](crates/reg-readers/NEW-PROVIDER.md) describes the
CSV files a provider without a machine-readable export fills in, and how to take them in.

## Releasing

Use the `release` skill (`.agents/skills/release/SKILL.md`, `/release` in Claude Code).
