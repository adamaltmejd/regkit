# Register Research Toolkit

Tools for research on Swedish register data. Find variables in registers from SCB,
Socialstyrelsen and other data holders, and let an AI agent such as Claude Code or Codex
write your analysis code on mock data, without seeing the real data. The code then runs
where the data is, on SCB's [MONA](https://www.scb.se/mona) or a private research server.

- **Browse the catalog:** <https://regkit.se>. An agent reads it over MCP at
  `https://regkit.se/mcp`.
- **A data steward's catalog** shows the data that steward holds. SWECOV's is at
  <https://data.swecov.se>, for agents `https://data.swecov.se/mcp`. A steward's site may
  need a password, which the steward gives out.
- **Install:** the [plugin's README](plugins/regkit/README.md) has the commands for Claude
  Code and Codex, and the first step.
- **Report a problem:** with "Report a problem" on regkit.se, or in an
  [issue](https://github.com/adamaltmejd/regkit/issues).

## For developers

  | Package                               | Description                                                                         |
  | ------------------------------------- | ----------------------------------------------------------------------------------- |
  | [`crates/`](crates/)                  | Rust: `reg-meta` server, `reg-build`, `reg-mock`, `reg-run` and `reg-export-gate`   |
  | [`reg_webapp`](reg_webapp/)           | Server container, edge worker and catalog SPA                                       |
  | [`reg_mona_runner`](reg_mona_runner/) | `extract.R`, the extract runner a steward's data manager runs inside MONA           |
  | [`reg_export_gate`](reg_export_gate/) | `export_gate.R`, the check a MONA pipeline runs before anything is exported         |
  | [`plugins/`](plugins/)                | The `regkit` agent plugin                                                |

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for how the packages fit together.

### Local server

`reg-meta serve` runs the HTTP API and `/mcp` on a local catalog. Each release carries
`reg-meta` for Linux x86_64 (`reg-meta-x86_64-unknown-linux-gnu`) and the catalog,
`reg_meta.db.zst`; on other platforms build it from a checkout
(`cargo build --release -p reg-meta`). Check both against the SHA-256 digest the release
page shows for each asset, then:

```bash
mkdir -p catalog
zstd -d reg_meta.db.zst -o catalog/reg_meta.db
mv reg-meta-x86_64-unknown-linux-gnu reg-meta && chmod +x reg-meta  # a source build is target/release/reg-meta
./reg-meta serve --db catalog --port 8000
```

`serve` answers `/api/*`, `/openapi.json` and `/mcp` on `127.0.0.1` (`--host` changes
it).

### Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
