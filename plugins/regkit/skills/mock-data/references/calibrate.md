# Calibrating from delivered data

Step 4 of the `mock-data` skill ([SKILL.md](../SKILL.md)): shape the mock after a delivery,
from the published aggregates of its describe package.

On **each delivery** (when data first arrives, and again on every new delivery), prompt
the user to run `describe_data.R` on the server (`project-data` skill, `references/delivered-data.md`). For
calibration, choose the sources the mock needs and few years of each:

```bash
reg-mock describe --project project_data.json \
  --answers .regkit/mock/answers --out describe_data.R --figures lisa=2015,2020
```

`calibrate` reads that package's published aggregates, never a row. Run it only once the
user has approved the package for model access and it is imported to
`results/<date>-describe/` (`delivered-data.md`, step 3; on a runner server
`results/<run>/`).

To have the delivery's own codes and their shares for a column `describe` reads for
structure only (a diagnosis or ATC column without a code list), give its binding
`"statistics": "code"` before `describe`. The export then holds its code counts, so ask
the user first, and never on free text (notes, names, addresses).

1. **Update `project_data.json`** first with any delivery facts (`delivery`, `stored`,
   `unit`, `unit_key`, manual items; `project-data` skill). Re-run `reg-mock fetch` if
   anything else than `delivery`, `stored`, `unit`, `unit_key` and `statistics` changed,
   such as a source's `period`, its bindings or a manual item.
2. **Draft the rules from the package:**

   ```bash
   reg-mock calibrate --project project_data.json --rules .regkit/mock/mock_rules.json \
     --answers .regkit/mock/answers --package results/<date>-describe \
     --out .regkit/mock/mock_rules.draft.json --persons <national|N>
   ```

   `--persons` states what the delivery covers: `national` for every resident, else the
   number of persons it covers (a sample or cohort: `--persons 25000`). The package cannot
   say. Ask the user and never guess; if they do not know, leave the option out, and every
   `rows_per_unit.mean` stays as it is.

   The current rules must compile; the draft keeps them and replaces a field only where
   the package publishes the figure: `null_rate`, `zero_rate`, `weights` (published row
   counts), `codes` (where a file's column lacks a delivered code), the five `quantiles`
   and `rows_per_unit`. A suppressed figure keeps the current value: **never**
   reconstruct, interpolate or guess withheld values, in the draft either. The draft
   compiles, and `--rules` is never written over.
3. **Work through what it prints** (stdout, `warnings`, each with a `code`, `at` and
   message) and tell the user what it means for their mock:
   - `not_carried`: the field kept its value. Where the message names codes to add to
     `manual.codes` or a lookup file, or a `project_data.json` edit, propose it and run
     again.
   - `min_dropped`: the draft removes a column's `min`, which the published figures
     contradict: tell the user.
   - `number_values`: rows of a number column hold values that read as no number. Where the
     file writes a decimal comma, propose `delivery.layout.separator` and `decimal` and
     describe again; else ask what they stand for.
   - `date_values`: dates the mock would write otherwise than the delivery: propose the
     named `stored.special_values` or `stored.date_encoding` and run again.
   - `dropped_share`: rows hold codes the package does not name and the column has no
     other code to take them, so the named codes are drawn too often.
   - `missing_shape`: the mock writes every missing draw as a missing-value code, in equal
     shares.
   - `pooled_years`: codes and number quantiles are the described years pooled.
   - `rows_per_unit`: each mean is delivered rows per **eligible** person and year among
     those `--persons` states. A number of persons is taken to have Sweden's age structure
     every year: for a cohort that does not (one age, or only the old), set `mean` = rows /
     (eligible persons × years) from what the user says about it. Below 1, `mean` is the
     share with a row and nobody gets two in a year; from 1 up, everybody has a row. A source
     of any other unit than `person` is left as it is. For a firm source, `mean` = rows
     / (firms the delivery covers × years), from a number the user states. A `per_key` source is left too: its `mean` is per pool
     instance, which the package does not count. Never guess a number of persons or firms.
4. **Show the user how the draft differs** from the rules. Once they accept, move the
   draft over `.regkit/mock/mock_rules.json`, compile and regenerate
   `.regkit/mock-data/`.
5. **Verify mock realism:** run `reg-run local describe` (or `Rscript describe_data.R`
   locally in MONA mode) and compare the mock package's `quantiles.parquet`,
   `statistics.parquet` (mean and SD) and `counts.parquet` against the real approved
   package.
