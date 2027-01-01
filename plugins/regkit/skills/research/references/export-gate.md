# The export gate

The release stage is the toolkit's export gate, not project code. Its source is the
`reg_export_gate/` folder of the toolkit repository
(<https://github.com/adamaltmejd/regkit/tree/main/reg_export_gate>), with the reasons for
each rule in `DESIGN.md`. A project holds a pinned copy of its bytes and never a variant:
never edit it, wrap it or paste it into project code. The R file imitates the Rust gate (the
`reg-export-gate` binary a runner server and `reg-run local` run), which is the reference
and can be ahead of it.

**Pinned versions: export gate 0.18.0 (`export_gate.R`, which MONA runs), cell key
0.8.0.** The files ship with this plugin, in the `project-setup` skill's `pinned/` folder,
and a project copies them from there, byte for byte: never from the network. Their versions
are the plugin's, independent of the catalog release a project orders from
(`regkit_version` in `project_data.json`), so a project ordered at an older catalog release
keeps that release for its order and mock data and still runs these files. A newer R gate
arrives with a plugin update and is a deliberate re-pin ("What changed"), never picked up
silently. A runner server and `reg-run local` run the `reg-export-gate` binary at the latest
release instead, whose version can be newer than the R file's.

Each SHA-256 here, in `PINS`, in `[gate]` and of the schema and policy in `receipt.json`
is of the file with CRLF line endings read as LF (`sha256sum` gives it for a file with LF
line endings), so an upload or an editor that rewrites line endings changes none of them.

| File                           | SHA-256                                                            |
| ------------------------------ | ------------------------------------------------------------------ |
| `export_gate.R` (0.18.0)       | `ea831fc7ed012913b56f261b2b7047099c3b3ef96903ab198a4a68ab75fd9fc7` |
| `aggregates.schema.json` (6)   | `d5db5b13dc0b76f91a22c10e477c21acb348c5766d7482651a6c76c67855ac3a` |
| `aggregates-min10.policy.json` (8) | `a206f43141f91c4297ac7312496daf00992fecc5c88522a35fcb75b82019f299` |
| `cell_key.R` (0.8.0)           | `fd376f6610a3722489b76e8c0f8cf746de763ed4e72058b2ac0c2ca9ff957d54` |

The schema has one file per kind of figure: `counts`, `statistics` (means and standard
deviations), `quantiles`, `coefficients`, `models` (fit and joint tests), `design` (an
estimator's settings) and `support` (the cells model rows rest on), each `.parquet`. The
gate reads no other table file, an edited copy of this one included. For a figure that no
table holds, leave it out and ask the researcher to request the table shape from the
toolkit; never put it in a file that means something else. A project that needs another
policy: [own-policy.md](own-policy.md). The researcher decides that.

## The disclosure policy

The gate applies the disclosure control; the pipeline supplies the evidence. The
pipeline writes each count as its true persons and their cell key, and each statistic
as computed; the gate writes the published counts, suppresses what rests on too few
true persons and rounds. It derives nothing. The default policy (`aggregates-min10`):

- **A floor of 10 true persons** under every published figure (a true count of 0 is
  published as 0). Which figure rests on what is in the table "Suppressed" below. A
  project's own policy may set a higher floor (`min_cell_count`); a quantile keeps its
  own minimum where that is higher still.
- **Noise on every count**, up to 5 either way, drawn from the true count and its cell key.
  Every published N is perturbed, a model's rows and clusters included.
- **4 significant digits** for every statistic.
- **Review flags.** The pipeline may mark a row for the reviewer with one of
  `small_group`, `nested_sample`, `sensitive_outcome`, `few_clusters`,
  `discrete_outcome`, `dominance`. The gate adds flags of its own. A flag never
  suppresses anything; [mona-review.md](mona-review.md), "Flags", says what each asks of
  the reviewer.

Each choice and its source is in the design (`DESIGN.md` above), "The disclosure control",
"`aggregates` version 6".

**What the gate does with a small cell.** It suppresses the figure (a null) and
everything resting on it, records the suppression in `receipt.json` and passes. A small
cell never refuses, so a mock run that passes predicts a real run that passes. A refusal
means a pipeline bug, which the mock run shows too. Real data can still refuse where the
mock passed: a file over the size caps (`too_large`), a real value shaped like an
identifier (`identifier_pattern`), or an impossible real value the mock data did not have.
The researcher investigates those on the server.

### Refused

A refusal names its category, then per finding a rule, a file and a column, or a `position`
(in the sorted file list or the column order) where the schema does not declare the name. It
never gives a row or a value.

| Rule | What is wrong | What to change |
| --- | --- | --- |
| **`structure`** | | |
| `design_invalid` | The column holds an impossible value: | |
| … `statistic` | not `mean` or `sd`, or null | a median or percentile goes in `quantiles.parquet`, a share in `counts.parquet` as counts |
| … `term` | null | name the term |
| … `cell` | null, declared twice for one row, or the cell's keys match no row | call `term_counts()` once per term, with the same `at` as the row |
| … `cell_true` | null | take the cells from `term_counts()` or `model_counts()` |
| … `inference` | not `normal` or `resampling`; set with no p-value or interval beside it; or missing where one is supplied | set it exactly on the rows that supply one |
| … `p_value` | supplied on a `normal` row | leave it null: it is derived after import |
| … `rank`, `restrictions` | below 1, or `rank` null beside an estimate | stage the fit's rank without absorbed levels |
| … `std_error`, `wald_chi2`, `first_stage_f`, `r_squared` | one of the first three negative, or `r_squared` above 1 | stage null where the statistic does not apply |
| … `clusters_true` | below 1, or more clusters than estimation rows | pass `clusters =` one id per estimation row |
| … `unit` | named without its count, or a count without its name | take both from `cell_counts(..., unit =)` |
| … `top_1_share` | one share without the other, or not 0 ≤ `top_1_share` ≤ `top_2_share` ≤ 1 | take both from `dominance_shares()` |
| `truth_invalid` | A true count that cannot be: negative; `nonzero_true` above the row's persons or units; `params_true` below `rank`; `obs_true` below `n_true`; `cell_true` above its row's `n_true`; a count of units, rows or clusters without `n_true` | count everything on the same rows, those the figure was computed on |
| `cell_key_invalid` | A key without its count or a count without its key, a key that is not 0 on a true 0, or a key out of range | take count and key together from `cell_counts()`, `term_counts()` or `model_counts()`; never fill either after a merge |
| `review_flag_invalid` | A code the policy does not list | use a code from the list above |
| `too_large` | A file, staged or as the gate writes it, over 8 MiB or 100,000 rows, or a receipt or review too long to read back | publish fewer rows; the researcher may raise the caps ([own-policy.md](own-policy.md)) |
| `missing_column`, `extra_column`, `column_order`, `column_type` | The columns are not those the schema stages, in its order and types | stage through the template's `src/staging.R`, unedited |
| `unreadable` | Not a Parquet file, or text that is not UTF-8 | the same; read text with its right encoding |
| **`disclosure`** | | |
| `unsupported_statistic` | A figure without what it rests on. **The column named is the figure's, not the missing one** | on the rows where that figure is set, look for a null `n_true`; for a mean, SD or control mean a null `nonzero_true`; for a model figure a null `obs_true` or `params_true`, or no cell in `support.parquet`; for `wald_chi2` a null `fit_params_true`. `src/staging.R` drops a column whose name the schema lacks, so check the spelling too |
| `nan_value` | A `NaN` | pass every result through `release_tables()`, which makes it null |
| **`backstop`** | | |
| `identifier_pattern` | A published label, number or date has the shape of a personal or organisation number | take ids out of the labels; on a real value the researcher looks |
| **`inventory`** | | |
| `missing_file`, `extra_file`, `hidden_file`, `not_a_file`, `reserved_name` | The staging folder does not hold exactly the schema's files | let only `src/staging.R` write there |
| **`setup`** | Not the analysis: | the researcher looks at it |
| `arrow_missing`, `arrow_too_old`, `jsonlite_missing`, `sha256_missing` | The R gate needs R 4.2 or newer, `arrow` 9.0.0 or newer, `jsonlite`, and `digest` on R older than 4.5, and could not install them | install the package from the server's repository |
| `output_not_gate_export`, `output_not_removable`, `export_not_writable`, `move_failed` | The export folder holds something the gate did not write (`desktop.ini`, say), cannot be written, or is open in another program | empty it or close the program, and run again |
| `schema_unreadable`, `schema_invalid`, `policy_missing`, `policy_unreadable`, `policy_invalid`, `policy_version`, `policy_schema_mismatch` | A file cannot be read, the schema is not the table file this gate ships, or the policy does not fit it | take the pinned files again ("Schema migrations"); for a project's own policy, [own-policy.md](own-policy.md) |
| `staging_missing`, `output_parent_missing`, `paths_overlap`, `source_invalid`, `baseline_invalid` | The call to the gate is wrong | on MONA, take the template's `run.R` again |
| `internal_warning`, `internal_error` | R, arrow or the disk failed inside the gate | reproduce it on mock data; if it only happens on the server, the researcher looks |

### Suppressed

`receipt.json` lists these per file under `files[].suppressed`: the column, the rule and the
rows. A figure several rules reach is listed under the first.

| Rule | Why the figure is null | What to change, if it matters |
| --- | --- | --- |
| `count_units_too_small` | The count is of 1 to 9 persons or units, or of units or rows on 1 to 9 persons | merge groups |
| `statistic_support_too_small` | Fewer than 10 persons (or units, where the row counts them); for quantiles fewer than 100 for p10 and p90, 40 for p25 and p75, 20 for p50 | merge groups, or leave out the outer quantiles |
| `cell_too_small` | A support cell of the row has 1 to 9 persons; `cell` names it (the first in `support.parquet`) | widen that comparison or pool it; never drop the cell from the declaration |
| `contributors_too_small` | A mean, SD or control mean on 1 or 2 persons (or units) with a non-zero value: times its count it is their total | merge groups |
| `cell_key_zero` | The count's key is 0: a key was lost on the way (an honest key sum is 0 once in 67 million, so one row can be chance) | take the key from `cell_counts()` |
| `residual_df_too_small` | The published `n_obs` less `params_true` is below 15 | fewer parameters, or a larger sample |
| `cluster_count_too_small` | Fewer than 10 clusters, or a published count of clusters less than 10 below the published persons. Clustering by person always is. The row's supplied p-value and interval go too | nothing: report the estimate and its standard error ([regression.md](regression.md), the item "Clusters") |
| `clustered_inference` | A supplied p-value on a clustered model, or an interval not labelled `normal` | do not supply it |
| `intercept_only` | Any model figure but the estimate on a fit with one parameter (a control mean), or a test that spans one | stage the estimate, with `rank`, and leave the inference and test statistics null |
| `few_parameters` | `r_squared` where `rank` is below 3 or null | stage it as null |

## The disclosure stage

The pipeline has one disclosure stage, between the analyses and the staging writer. It
writes, for each table:

1. **Counts as truths and keys.** Every published count comes from `cell_counts()`
   (`src/disclosure.R`, through `ck_key_sum()` in
   [cell_key.R](../../project-setup/pinned/cell_key.R), with the keys `read_keys()` reads
   once for the step), from the persons behind the cell, never from a computed count.
   Every helper between a step and `cell_counts()` takes `keys`, one passed to
   `lapply(..., keys = keys)` too: the step reads the key file once, and a helper that read it
   itself would read and check it again on every call.
   It returns `n_true` and `n_key`, and with `unit =` (and `unit_id =` or
   `unit_rows = TRUE`) also `unit`, `units_true` and `units_key`: a count of a second unit beside the persons (schools, firms, cutoffs,
   person-years), keyed by that unit's own record keys. The gate writes `n_persons` and
   `n_units` from them. A statistic of a variable defined on a group (a household's or
   family's income, a workplace's or school's size or mean) is shared by every person in
   that group: count the group as the row's unit (`unit = "household"`, `unit_id =` its
   id), so the gate floors the statistic on the households, not only on the persons. The
   same holds when each person carries the group's value as a column of their own
   (family disposable income on every family member's row). When it is unclear whether a
   variable is defined per person or per group, read its definition in the catalog
   before writing the step. A share is one `counts.parquet` row per outcome category, never
   a ratio.
2. **Model rows and their cells.** A regression's terms come from `term_counts()` and a
   model row from `model_counts()` (`src/disclosure.R`): `n_true` and `n_key` over the
   estimation sample's persons, `obs_true` and `obs_key` over its rows (the gate writes
   `n_obs`), `params_true`, every estimated parameter with absorbed levels, and the
   support cells in `support.parquet`, one row per cell, which the pipeline declares
   ([regression.md](regression.md)); the toolkit infers no cell from a model.
   The gate floors each cell, suppresses a row's cell statistics when one has 1 to 9
   true persons (`cell_too_small`), and publishes each cell's count. A 0/1 outcome's
   cells are split into ones and zeros by person (`outcome =`). Where they partition a
   cell (one row per person), a share, a control group's too, is derived from their
   noisy counts (`control_1`, `control_0`); where a person has rows on both sides of the
   outcome they do not, and a share comes from a person-level outcome or counts of
   rows. `rank` is the
   rank without absorbed levels. A clustered model passes `clusters =`, each estimation
   row's cluster id, and `cluster_unit =`, the unit whose keys prepare_keys() made for
   those ids (`"person"` when clustering by person), and gets `clusters_true` and
   `clusters_key`, from which the gate writes `clusters`; under multiway clustering pass
   the dimension with fewer clusters. A comparison group's mean of a continuous outcome
   (a control mean) is an intercept-only model's `(Intercept)` row on the comparison
   group, that group its one cell ([regression.md](regression.md)). That row alone carries
   `nonzero_true` among the coefficient rows, from `dominance_shares()`.
3. **Statistics as computed.** Means, quantiles, estimates and standard errors
   unrounded and unsuppressed: the gate does both. In `statistics.parquet`, `statistic` is
   `mean` or `sd` and `variable` names what it is of, and every row carries
   `nonzero_true` (`dominance_shares()`), the persons with a non-zero value, the fewer of
   persons and units where the row counts a unit. Never stage a minimum, a
   maximum or a percentile (the median included) outside `quantiles.parquet`, nor a share
   or a count as a statistic: the gate does not stop these (the head of
   `src/disclosure.R` says why). Quantiles on an integer scale use
   `type = 1` (no interpolation, e.g. `quantile(x, probs, type = 1)`), since interpolated
   fractional quantiles narrow N. A statistic is null only where it
   does not apply. A non-finite one (0/0, a mean over an empty subset, which the mock
   data may never produce) is such a null: the template's `release_tables()` nulls
   every NaN and infinity, since the gate refuses a NaN (`disclosure`, `nan_value`). A
   mean of a magnitude that is non-negative by definition carries `top_1_share` and
   `top_2_share` (`dominance_shares()`, with the statistic's weights and protected
   unit), check-only, for the gate's `dominance` flag, in `statistics.parquet` and on a
   mean published as a coefficient row (a control mean). A mean of a transformed
   non-negative variable (demeaned, standardized, logged) carries the raw variable's
   shares (`dominance_shares(..., value = "income_demeaned", raw = "income")`). A variable
   that can be negative takes `shares = FALSE`, which leaves them null.
4. **The minimal set.** Never publish what a reader can derive from the published
   figures: no degrees of freedom, adjusted R², model F or its p-value, Wald p-value,
   and no p-value or interval on the normal or t reference from `estimate` and
   `std_error` ([scripts/derived.R](../scripts/derived.R) derives them after import),
   and never root mean squared error, log-likelihoods or information criteria. Supplied
   inference (`p_value`, `ci_lower`, `ci_upper`) is only what cannot be derived: a
   robust bias-corrected interval (`inference` `normal`, interval only), a bootstrap or
   wild-cluster figure (`inference` `resampling`), 95% intervals. On a clustered model
   only a `normal` interval is published: the gate suppresses a supplied p-value, and
   any other interval, wherever `clusters_true` is set, since a resampling figure's
   possible values give the true cluster count back. The `normal` interval too is published
   only beside a published `clusters`, so never when clustering by person
   ([regression.md](regression.md), the item "Clusters"). No standard error on a descriptive
   mean (a control mean), and never, for one sample, figures from which its mean's
   standard error or its N can be solved, in a descriptive table too: the combinations are
   in [regression.md](regression.md), "Figures that give N back". The gate suppresses
   every model statistic but the estimate of an intercept-only fit (`params_true` 1,
   `intercept_only`), and the reviewer checks the rest. Never a t-reference
   figure with degrees of freedom from N: it would carry the exact N. A first-stage F is
   a `coefficients.parquet` row under its endogenous variable, using exactly the
   variance behind the published `std_error`.
5. **Review flags** (optional). Set `review_flag` on a row the reviewer should check
   with extra care, one code from the list above, the one whose check is
   most at stake: `small_group` for a figure on a group just above the floor (and a
   weighted fit whose weight sits on a few persons, or a saturated block),
   `nested_sample` for one of samples a few persons apart (a bandwidth grid, horizons),
   `sensitive_outcome`, `few_clusters`, `discrete_outcome` for a mean, difference,
   standard error or resampling bound of a discrete outcome on fewer than a few hundred
   persons (`term_counts(..., outcome =)` sets it on a 0/1 term whose smallest cell has
   fewer than 300), and `dominance` for a magnitude over units one of which may
   dominate where the gate has no shares (a variable that can be negative). The gate
   adds its own flags after the pipeline's code. The flags go
   to the human's review, never to the export.
6. **What the gate does not stop.** The gate checks each row, not what the rows give
   together. Write the tables so that these do not arise; the human's review is their
   only other check ([mona-review.md](mona-review.md), "3. What to check"):
   - A Total row beside groups of which one is suppressed or left out: the difference
     gives that group back, roughly where the counts have noise.
   - Figures that pin a group's exact N: a Total row beside all the groups' means, and
     one group's figures in repeated exports.
   - A weighted quantile where a few persons carry much of the weight: the floors count
     persons, not weight, so it can be one person's value.
   - An intercept, a difference beside its control mean, or a term of a model without an
     intercept, that gives a group's mean the gate would suppress (1 or 2 persons with a
     non-zero value).
   - One small group inside many margins with different neighbours: each gives a
     difference with its own noise, and their average comes close to the group.

`n_key` is the key of `n_true`, never a count. `n_true`, `n_key` and the other columns ending
in `_true`, `_key` or `_share` hold true figures: the gate reads them and never exports them. The
columns `n_persons`, `n_units`, `n_obs` and `clusters` are the gate's to write.

## Cell keys

The noise is safe only while the keys are secret and stay the same. They are in one file on
the server that holds the data: `.regkit/keys/cell_keys.csv` in the project folder on MONA,
the runner's own file on a runner server. It is never uploaded, exported or committed, and
the agent never opens it. The pipeline's key step makes it on the first run and adds keys for
new persons; existing keys never change, and a mock run has a file of its own.

New keys give every count new noise, and a table published under both the old and the new
loses its protection. So start a new key epoch only on the researcher's explicit request,
with `REG_NEW_EPOCH=1` for one run (on a runner server a human arms it). Deleting the project
folder on MONA deletes the keys and has the same effect: tell the researcher. When a run stops
because the key file is missing, the researcher restores it, or decides to start over.

## The pipeline's last step

The pipeline's last target, `staged`, writes every file of the schema into a fresh staging
folder on every run. Then the gate runs, with nothing after it writing to the export folder:
`run.R` calls it on MONA, the runner itself on a runner server. On a pass the gate writes the
export anew from the checked figures, with `receipt.json`: the hash of each file, the versions
of the gate, schema and policy, the code that ran and every suppression. On a refusal there is
no export, and an earlier one is gone.

The report of a refusal is `.diagnostics/export_gate_report.json` beside the export folder.
Read it after a mock run. A real run's stays on the server: on MONA the researcher tells the
agent the category code; on a runner server the run's status carries the findings.

## The review on MONA

Before an export leaves MONA the researcher reviews it there; the agent sees nothing of it.
Give them [mona-review.md](mona-review.md), which has the steps and every check.

## Importing an export

Before unpacking an archive, check that it holds only the schema's files and `receipt.json`:
no other file, no path that leads out of the folder and no link. Before reading an export,
check each file's SHA-256 against `receipt.json` (it hashes the files the gate wrote), and the receipt's schema and policy hashes against the project's
pins; on MONA its gate version too (a runner server's receipt names that server's binary,
which the project does not pin). A mismatch is a rejected import. The receipt is unsigned: it
shows integrity, not that the gate ran. On a runner server `reg-run wait` does the file
check, and checks the receipt against the SHA-256 the human approved, before it
installs the package in `results/<run>/`.

The receipt's `source` names the code: on MONA a `tree` hash, which
`reg-export-gate source-hash <checkout> run.R src data` (leave `data` out when the project has no `data/` folder) on the batch's commit reproduces; on
a runner server the `commit` it ran.

The figures the export does not publish are derived after import by
[scripts/derived.R](../scripts/derived.R):
`derived_inference("results/<folder>", absorbing = c("<model>", ...))` gives, for
`coefficients.parquet`, the degrees of freedom, the normal- and t-reference p-value and
95% interval, and the few-cluster t reference on a published `clusters` (G − 1 degrees
of freedom); for `models.parquet`, the degrees of freedom, adjusted R², the model F and
its p-value, and the Wald p-value. The degrees of freedom are `n_obs` less `rank`, and
only for a model that absorbs nothing: name every model with absorbed fixed effects in
`absorbing`, since the published `rank` leaves their levels out, and it gets no degrees
of freedom or figures resting on them. A joint test whose reference is F(q, G − 1)
publishes `wald_chi2`, `restrictions` and `clusters` on its test row; `wald_f` (the Wald
statistic over its restrictions) and `wald_f_p_value` rebuild it after release. Each
rests on the published, perturbed `n_obs` (and `clusters`) and is labelled so
(`basis`): report it as derived from the perturbed N (and G).

## Schema migrations

A gate reads one `aggregates` table file, the one in this plugin's `pinned/` folder (now
version 6), by its bytes (line endings aside): a gate that changes it drops the old one, and
release notes and the plugin update say so. A project pinned to another file is refused at
setup (`schema_invalid` or `policy_schema_mismatch`, by what differs), before the job on a
runner and under `reg-run local`, and the gate (Rust and R) and `reg-run local` print a line
beside the refusal naming the version the gate reads.

**5 to 6** (gate 0.17.0): `statistics.parquet` gains `variable`, its `statistic` is
`mean` or `sd`, and it and `coefficients.parquet` gain `nonzero_true` ("What changed",
"After 0.125.0: export gate 0.17.0"). A project on toolkit 0.119.0 or later pins version 5.
An older one takes the current pinned files ([UPGRADING.md](../../../UPGRADING.md),
"Re-pin the gate files") and makes what it stages match the shipped schema, starting from
the template's `src/staging.R` and `src/disclosure.R`. Outputs a gate wrote under an old
version stay valid as record; a newer gate does not verify their receipts.

## What changed

Each version of the gate or the template that a project on toolkit 0.119.0 or later
re-pins to, newest first: which files to replace unchanged, what changes in the project's
own code, and what the first review after it shows. Copy replaced files from the
`project-setup` skill's `pinned/` and `template/`, never by hand.

### After 0.126.0: export gate 0.18.0

- **Replace unchanged:** on MONA `export_gate.R` and `run.R` for its `PINS`; on a runner
  server `reg-run update <server>`. The schema, the policy and `[gate]` in `runner.toml`
  do not change.
- **In the project's code:** nothing, unless a pin holds the hash of a file with CRLF line
  endings: pin its hash with CRLF read as LF ([UPGRADING.md](../../../UPGRADING.md),
  "After 0.126.0: export gate 0.18.0").
- **What changed:** the receipt names the schema and policy by their hash with CRLF read
  as LF, so after an upload to MONA that rewrote line endings it still matches `PINS`.

### After 0.125.0: export gate 0.17.0

- **Replace unchanged:** the schema and policy (versions 6 and 8), and on MONA
  `export_gate.R` and `run.R` for its `PINS`; on a runner server the two `[gate]` lines of
  `runner.toml`, then `reg-run update <server>`. `src/disclosure.R` from the template:
  first move any function of the project's own in it to another file in `src/`, listed in
  `SRC_FILES` in `src/pipeline.R`.
- **In the project's code:** name each statistic `mean` or `sd` with its `variable`;
  merge `dominance_shares()` on every statistic's rows and on a control mean's row
  (`shares = FALSE` only for a variable that can be negative). A table file of the
  project's own gives way to the shipped one, and its figures are staged in those tables
  ([UPGRADING.md](../../../UPGRADING.md), "After 0.125.0: export gate 0.17.0").
- **What changed:** a mean, standard deviation or control mean on 1 or 2 units with a
  non-zero value is suppressed, as is a count with a cell key of 0; new review flags. The
  gate reads only the table file it ships, by its bytes; a project's own or edited one is
  refused (`schema_invalid`). A project's own policy may set a floor above a column's own
  minimum, such as 20, the shipped median's; each figure takes the larger of the two. Such a
  policy was refused before (`policy_schema_mismatch`).
- **First review after it:** `statistics.parquet` is not compared with the approved export
  (its columns gained `variable`): every row is new and none is listed as removed, so a newly
  suppressed statistic is not marked as a change. In the other files it shows as changed.

### Plugin 0.39.0: cell key 0.8.0

- **Replace unchanged:** `cell_key.R` (0.8.0), and on MONA `run.R` for its `PINS` (upload
  it again with all of `src/`, carrying the project's `DATA_DIR`, `PACKAGES` and any
  `MEMORY_GIB` or `TEMP_DIR` into it first). The gate, schema and policy are unchanged, so `[gate]` in `runner.toml` stays.
  Add `.regkit/staging-describe/` and `.regkit/tmp-describe/` to `.gitignore`.
- **What changed:** `ck_key_sum()` is exact at any row count. Before, a cell of more than
  2^27 rows (about 134 million) could get a wrong key, and so another key's noise. The
  record keys, the key file and its epoch are unchanged, and so is every count below that
  size. New: `ck_key_sum_db()` counts in DuckDB and fetches one row per cell
  (`ck_key_table_db()` gives it the record keys). `describe_data.R` counts with it, so a
  script generated from now on stops on an older `cell_key.R`.
- **First review after it:** only a count of rows in a cell above that size can differ.
