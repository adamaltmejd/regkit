# A project's own policy

Most projects use the shipped pair, `aggregates.schema.json` and
`aggregates-min10.policy.json`. The researcher may decide on another policy, against the data
holder's disclosure rules, and reviews it before any real release. The agent drafts or edits
one only when the researcher asks, and never changes a parameter to make a failing run pass.
A policy chosen only for mock runs does not authorize a real release.

The table file, `aggregates.schema.json`, is not the project's to change: the gate reads only
the one it ships, byte for byte. A figure with no table is left out and asked for
([export-gate.md](export-gate.md)).

## A policy

A policy is a `<name>.policy.json` (format `reg-export-gate/policy`, fields in [the gate's
design](https://github.com/adamaltmejd/regkit/blob/main/reg_export_gate/DESIGN.md), "Policy
format"). It must name the shipped schema and its version, or the gate refuses it
(`policy_schema_mismatch`). Put it in `src/` under its own name, beside the shipped files:

- on MONA, set `POLICY` and the file's SHA-256 in `PINS`, in `run.R`, which is then uploaded
  again;
- on a runner server, name it in `[gate]` in `runner.toml`; the server's admin puts the same
  file on the server and names its path in the server config.

The SHA-256 is of the file with CRLF read as LF, which `sha256sum` gives for a file with LF
line endings. The receipt records the policy's name, version and SHA-256, so whoever imports an export sees
which one ran. Before changing one of these, know what it does:

- **`statistic_significant_digits`** applies to every statistic. Raising it for a large
  estimate also publishes shares, small means and single-cell terms at that precision, which
  pins their N. Raise it only when a project's statistics are large magnitudes; a coarser
  display scale can always be applied after import.
- **`exact_units`** lists units that are not persons and whose counts are public (a design's
  cutoffs). The gate then publishes their `n_units` without noise, still floored on the
  row's persons. A human makes this change and the reviewer sees it. Never list persons,
  households, schools, firms or any other unit a count could identify.
- **`max_file_bytes` and `max_rows`**, the size caps, go up to 64 MiB and 1,000,000 rows.
