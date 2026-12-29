# A project's own schema or policy

Most projects use the shipped pair, `aggregates.schema.json` and
`aggregates-min10.policy.json`. The researcher decides on another one, against the data
holder's disclosure rules, and reviews it before any real release. The agent drafts or edits
one only when the researcher asks, and never changes a parameter to make a failing run pass.
A policy chosen only for mock runs does not authorize a real release.

## A policy

A policy is a `<name>.policy.json` (format `reg-export-gate/policy`, fields in [the gate's
design](https://github.com/adamaltmejd/regkit/blob/main/reg_export_gate/DESIGN.md), "Policy
format"). It must name the schema it is written for, or the gate refuses it
(`policy_schema_mismatch`). Put it in `src/` under its own name, beside the shipped files:

- on MONA, set `POLICY` (or `SCHEMA`) and the file's SHA-256 in `PINS`, in `run.R`, which is
  then uploaded again;
- on a runner server, name it in `[gate]` in `runner.toml`; the server's admin puts the same
  file on the server and names its path in the server config.

The receipt records the policy's name, version and SHA-256, so whoever imports an export sees
which one ran. Before changing one of these, know what it does:

- **`statistic_significant_digits`** applies to every statistic. Raising it for a large
  estimate also publishes shares, small means and single-cell terms at that precision, which
  pins their N. Raise it only when a project's statistics are large magnitudes; a coarser
  display scale can always be applied after import.
- **`exact_units`** lists units that are not persons and whose counts are public (a design's
  cutoffs). The gate then publishes their `n_units` without noise, still floored on the
  row's persons, so the file keeps the `n_persons` those persons are counted in
  (`exact_units_without_persons` otherwise). A human makes this change and the reviewer sees
  it. Never list persons, households, schools, firms or any other unit a count could
  identify.
- **`max_file_bytes` and `max_rows`**, the size caps, go up to 64 MiB and 1,000,000 rows.

## A schema

- A count names its true count as `units` and its key as `cell_key`, or setup refuses the
  schema (`units_required`). A check-only pair is named `<x>_true` and `<x>_key`. A column
  that starts with `n_` and does not end in `_true` or `_key` is one the gate writes.
- A model statistic (`std_error`, `p_value`, `ci_lower`, `ci_upper`, `first_stage_f`,
  `r_squared`, `wald_chi2`) is a `double`, and its file has `rank`, which names
  `params_true` as its `parameters`, beside an `n_obs` count, as the shipped
  `coefficients.parquet` does. A `wald_chi2` also names `fit_params_true` as its own
  `parameters`, a check-only integer nothing else names, as the shipped `models.parquet`
  does.
- A mean, standard deviation or estimate names a check-only integer column as its `nonzero`,
  as the shipped ones name `nonzero_true`, and its policy sets `min_contributors`; one that
  names `dominance` must. The count is read on every row, but not for an `estimate` with
  `cells` on a row whose parameter count is 2 or more (so in the shipped
  `coefficients.parquet` only on an intercept-only row). On a regression row nothing else
  goes with a suppressed figure, so every own figure on the same values (SD, SE, interval,
  total) names the same `nonzero`.
- Each parameter count, and the true count of `n_obs` and of `clusters`, is a column of its
  own that no other field names. A missing or shared one is refused (`schema_invalid`).

## Column types

`src/staging.R` casts each column to the type the schema gives it. The gate checks the type
as Parquet stores it:

| Schema type | Arrow types accepted     | R type      |
| ----------- | ------------------------ | ----------- |
| `integer`   | `int32`, `int64`         | `integer`   |
| `double`    | `double` (float64)       | `double`    |
| `string`    | `string`, `large_string` | `character` |
| `boolean`   | `bool`                   | `logical`   |
| `date`      | `date32[day]`            | `Date`      |

A `float32` or decimal column is refused (`column_type`). A dictionary column (an R factor) is
read as its value type.
