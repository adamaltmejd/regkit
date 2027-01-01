# <project name>

A register research project. `RESEARCH.md` says what it studies.

## Boundaries

- No agent runs on the server that holds the row-level data (<MONA, project P1234 |
  the runner server, project <name>>). A human starts, reviews and releases every real
  run.
- Row-level data never leaves that server. Only what the export gate passed and a human
  reviewed.
- Read an export only after a human has approved it for model access. Never ask for or
  read a real run's log, error text, diagnostics or screenshots.
- Read only this folder and the sources the researcher names.

## Layout

```text
RESEARCH.md        what the project studies
project_data.json  the data: the order, and what is delivered
run.R | runner.toml   MONA's batch script | the runner's jobs and gate pins
air.toml, jarl.toml   formatting and linting
rproject.toml, rv.lock, rv/, .Rprofile   a runner project's packages
src/               everything that runs on the server: flat, text only
data/              reference files the project writes: flat, text
tests/             local tests on small fixtures
questions/         one ticket per research question
reports/           local scripts that make tables and figures from an export
output/            mock tables; MONA: also a run's export/, review/, run_manifest.json (ignored)
results/           approved exports: MONA by date; runner results/<run>/ (ignored) and
                   manifest.json (committed)
.regkit/           mock/ (rules, committed); mock-data/, keys/, staging/, output/, targets/ (ignored)
```

## Commands

- Before a commit: `air format .` and `jarl check .`, where installed.
- Packages, <keep the line that applies>:
  - MONA: a new package goes in `PACKAGES` in `run.R` and into the personal R library
    here (`project-setup` skill, "R tooling").
  - Runner: `rv sync`. A new package goes in `rproject.toml` (`rv add`).

<Keep the one batch section that applies; delete the other.>

## A batch on MONA

The `research` skill, "A batch on MONA", has the whole procedure.

1. `Rscript run.R` until it passes the export gate, always a mock run on this machine.
2. Commit. With nothing uncommitted (`git status` shows nothing), `Rscript run.R` once more
   in this folder. Write the commit and the source id it prints in the ticket.
3. The researcher replaces the files in `src\` in
   `<MONA code folder, e.g. //micro.intra/projekt/P1234$/P1234_Gem/project>` with those in
   `src/` and submits `run.R` (the skill's `references/mona.md`, "The order of work").
4. The researcher compares the source id, tells you which steps gave warnings (names only),
   reviews the export and sends it out (`references/mona-review.md`).
5. Import it once the researcher has approved it for you to read (the skill, "Results").

## A batch on the runner

The `research` skill, "A batch on a runner server", has the whole procedure;
`references/runner.md` there has the remote and `REG_RUN_URL` ("Setting up the remote"), the
status codes, and what to do before trying an expensive step or changing the lockfile ("The
cache").

1. `reg-run local pipeline` until it ends `awaiting_review` (`finished` for a job with
   `export = false`).
2. Commit, then `git push runner HEAD:agent/<name>`.
3. `reg-run submit <project> agent/<name> pipeline` prints the run id.
4. `reg-run wait <id>`. A human approves the start and later the release; never open the
   review UI.
5. Commit `results/manifest.json`, which `wait` writes; never edit it.

A run that fails gives you a code, perhaps a short message and perhaps a human's note, and
nothing else. Reproduce it on mock data.

## Pins

- Catalog: <global | steward host>, release `<X.Y.Z>` (`regkit_version`). `reg-mock`,
  `reg-run` and `reg-export-gate` run at the latest release.
- Schema `aggregates` (version 6), policy `aggregates-min10` (version 8), cell key 0.8.0,
  as the `regkit` plugin ships them. Their hashes are `PINS` in `run.R` or `[gate]` in
  `runner.toml`; a run stops on a file that differs.
- Export gate: on MONA the pinned `export_gate.R` 0.18.0; a runner server runs its own
  `reg-export-gate`, and its receipts name that version.

## Skills (plugin `regkit`)

- `catalog-search`: what a register, variable or code means.
- `project-data`: change `project_data.json`; describe a delivery (`describe_data.R`).
- `mock-data`: make or update the mock files.
- `research`: questions, analyses, runs, batches, results.
