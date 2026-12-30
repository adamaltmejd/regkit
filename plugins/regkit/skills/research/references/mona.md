# A register project on MONA

[MONA](https://www.scb.se/mona) is Statistics Sweden's microdata platform. No agent runs
on MONA, and row-level data never leaves it: only aggregates checked by the export gate
do, after a human has reviewed them. The agent works on the researcher's machine, from
code, catalog metadata and mock data. Everything on MONA is done by the researcher.

## What MONA gives a project

- A project code `PXXXX` (`P` and four digits) and two network folders its members
  share: `PXXXX_Data`, read-only, where delivered files land, and `PXXXX_Gem`, for the
  project's own files. Data ordered directly from SCB may instead be delivered in SQL
  Server, data source `PXXXX`; the template reads files only.
- A batch runner. It starts one script with no arguments and no terminal, and writes the
  log beside it (`run.R` gives `run.Rout`). The log may show values: it never leaves
  MONA and is never pasted to the agent. Its R (4.6 for Windows) runs in code page
  1252, not UTF-8, and reads `.R` files in it, so code is ASCII (`run.R` checks).
- Upload through a web form: several files at once, text files only, no folders, no
  archives. Every uploaded file lands in one inbox folder.
- No Git and no internet. R packages install from MONA's own mirror.
- Its own export. So everything that leaves
  is in one folder, `output/export/`, in one format.

## Writing code that runs there

- Size a batch job for 80 GB of memory and 48 hours, and use at most 8 cores. Never size
  from the memory or cores R detects: it sees the whole server. `describe_data.R` sets its
  own limits ([project-data](../../project-data/references/delivered-data.md), "Delivered
  data", "Memory").
- A logged-in session is small (about 16 GB): run heavy steps as a batch job.
- Save partial results: a job can be stopped by a restart.
- Installed R packages may be older than the newest: do not require a very recent version.
- Uploads: text files, 10 MB each. Exports: 50 MB a month in total, so check the size of
  `output/export/` first.
- Never have the batch log mailed: it stays on MONA. Choose a notification without it.

Ask the researcher about anything not listed; do not assume.

## The project folder on MONA

The project folder is a folder in `PXXXX_Gem` by default (the researcher says where), with the same layout as the local one.
Everything the project writes on MONA stays inside it.

```text
<project>\
  run.R                 uploaded once, and again when it changes; submitted to the batch runner
  run.Rout              the batch log; stays on MONA
  src\                  every file from the local src/, replaced by each batch
  data\                 every file from the local data/, uploaded when it changes
  output\
    export\             only after a gate pass: the schema's files and receipt.json
    review\             what changed since the last approved export, as CSV; not exported
    run_manifest.json   what ran: file hashes, source id, versions; not exported
    .diagnostics\       the gate's report and review; not exported
  .regkit\
    keys\               the cell-key file; never leaves, never opened by the agent
    staging\, targets\  the run's working files
    exports\            each export that passed, by receipt hash; never leaves
```

## The order of work

1. **The data** (`project-data` skill). A project that waits for data drafts its order
   in `project_data.json` and sends it to whoever delivers: SCB, or a data steward
   following its own instructions. A project whose data is already delivered starts
   from `describe_data.R` instead: the researcher runs `describe_data.R` beside `run.R` on
   MONA through the export gate, reviews and exports the package, and the agent matches it
   to the catalog. Tell the researcher first how much memory the run takes, and to lower it
   on a server that allows a job less; how much free disk a very large register needs; and
   how to point the temporary files elsewhere
   ([project-data](../../project-data/references/delivered-data.md), "Delivered data", "Memory"
   and "Disk").
2. **Mock data** (`mock-data` skill). Files shaped like the delivery, in the project's
   `.regkit/mock-data/`. The pipeline is written and run on them first.
3. **A batch.** The agent finishes the batch locally: a mock run from a clean commit
   that ends in a gate pass and prints a source id. The researcher uploads every file
   in `src/`, empties the project's `src\` on MONA and moves the uploaded files from the
   inbox into it (and `run.R` beside it, the first time and whenever it changed; a new or changed file from
   `data/` into `data\`, and a file removed from `data/` deleted from `data\`), then
   submits `run.R`. Emptying first matters: a run stops on a file in `src\` that
   `SRC_FILES` in `src/pipeline.R` does not list, a removed one included. The source id
   covers every file in `data\` when the project has one, a retired one too.
   `targets` does not rerun a step when R or a package changes: a run records each result's
   versions in `run_manifest.json` (`built_with`, `"unknown"` where none were recorded),
   names at the end of `run.Rout` those that differ from the installed ones and goes on,
   and deleting `.regkit\targets\` (never `.regkit\keys\`) before a run remakes them.
4. **The run** reads `PXXXX_Data`, creates or extends the cell keys, builds the
   pipeline and ends with the export gate ([export-gate.md](export-gate.md)). It is
   real because `DATA_DIR` exists and MONA holds no mock data; a `DATA_DIR` that is
   misspelled or not reachable stops the run at once, naming both folders.
   Any failure, a refused gate included, leaves no `export\`. The researcher tells the
   agent only the refusal's category code (`setup`, `inventory`, `structure`,
   `disclosure`, `backstop`), or the step a run stopped in before the gate, never the
   log.
5. **Review and export.** On a pass the researcher reviews the export on MONA and sends it
   out; the agent sees nothing of the review. Tell them, in a few lines: the source id the
   local mock run printed, which the end of `run.Rout` must show too (equal ids mean the
   uploaded files are the committed ones); to give you the names on the line
   `TARGETS WITH WARNINGS`, never the warnings' text; and to follow
   [mona-review.md](mona-review.md), which you hand over whole. It has what each line of the
   log asks of them, what to read, every check the gate leaves to a person, and the sending.
6. **Import.** Outside MONA the import checks each file against `receipt.json`
   ([export-gate.md](export-gate.md), "Importing an export"). The agent sees the files
   only after the researcher has approved them for model access, and records the import in
   `src/approved.txt` (the skill, "Results"), which the next batch uploads with `src/`.

## A steward's delivery

A data steward holds an extract of register data in MONA and delivers from it. Its
catalog knows its holdings and its own file and column names, and its release can lag
the global catalog: the project's `regkit_version` follows the steward's release
(`catalog-search` skill, `references/data-stewards.md`); the local tools run at the latest
release (`project-setup` skill, `references/local-tools.md`) and the export gate is the
plugin's, whatever the release.

The researcher sends the reviewed `project_data.json` to the steward following the
steward's `order_instructions` (in `data.steward_config.presentation` of
`https://<steward-host>/api/context`). The steward writes the MONA order file and runs
the extract; the files land in the project's `PXXXX_Data`, one per delivered table (a
register delivered per year gives one file per year), with a `run_log.csv` whose row
and column counts can be checked against the order (`rows_counted` is the count the
extract made before writing), and which counts the rows of a
period-filtered file with a missing or unreadable period value (`rows_without_period`):
left out, or kept where the `filter` column says `OR no period`. A column the project enters by hand in a
catalog source is extracted by its name, and the run prints a `manual` line naming it
(and the steward's reason when the steward declined to offer it): the data manager
checks the approval covers it. A source entered by hand is added by hand. The project holds none of the steward's tools.

## Not yet tried on MONA

The template is verified locally, under `Rscript` and `R CMD BATCH`. A first real batch
is a trial of: how the batch runner starts `run.R` and from which folder; whether the
web upload changes line endings (the pin check and the source id read CRLF as LF, but the
receipt hashes the schema and policy as uploaded, so theirs would then differ from `PINS`);
creating and locking the key file on the network share; installing packages from MONA's
mirror.
