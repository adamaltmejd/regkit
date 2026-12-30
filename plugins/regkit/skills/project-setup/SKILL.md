---
name: project-setup
description: Set up a Swedish register research project folder so an agent can work in
  it, in a new folder or around an existing project. Writes the research spec, the
  run script and pipeline layout, the pinned export gate and the agent instructions,
  then hands over to the data order and mock data. Use when the user starts a register
  project, or wants an existing one organized for mock runs, batches and gated exports.
---

# Project setup

Setup prepares the folder. It does no research: it proposes no research questions and
writes no analysis. Its one run is of the empty pipeline, to check the tooling (section 3,
item 9). The `research` skill does that work afterwards, and the first run on mock data
happens there.

The row-level data is on a server no agent runs on: MONA, or a private server with the
toolkit's runner (`reg-run`). The agent works in the project folder, on code, catalog
metadata and mock data. Read only the project folder and the sources the user names.
Never ask for or use the user's server access.

## 1. Look, then ask

Look at the folder first: is it a Git repository and is it clean, and which of
`AGENTS.md` or `CLAUDE.md`, `RESEARCH.md`, `project_data.json`, `run.R`, `runner.toml`,
`_targets.R`, `src/` and other code exist. Then ask only for what the folder does not
answer, in one round:

1. Is this a new project or an existing one? The folder the agent was started in is the
   project folder.
2. What is the research about, in a few sentences? Skip it if `RESEARCH.md` says.
3. Where does it run: on MONA, or on a server with the toolkit's runner?
   - **MONA:** the project number (`P` and four digits) and the full path of the folder
     the project's code goes in. MONA normally gives a project `P<nnnn>_Data`
     (read-only; delivered files, often in a subfolder) and `P<nnnn>_Gem` (shared space
     for the code). Offer these defaults, with forward slashes, and let the user correct
     them (some projects use another layout; never assume the path):
     `//micro.intra/projekt/P<nnnn>$/P<nnnn>_Gem/<project>` for the code.
   - **A runner server:** the project's name on the runner (a slug, which the server's
     human sets up), the server's R minor (its `toolchain` label, such as `4.5`) and the
     job's `cpus` and `memory` within the server's budget. The server's config holds its
     paths and data.
4. Is the data delivered? On a runner server that is all to ask (the server's config holds
   the folder). On MONA, if so, the full path of the folder the files are
   in, and their format. Offer `//micro.intra/projekt/P<nnnn>$/P<nnnn>_Data/<subfolder>`.
   Accept only an absolute path: `D:/...` or `//server/share/...` on Windows (`/delivery`
   and `D:delivery` are not absolute there). `run.R` changes to the code folder, so a
   relative path would look for the data beneath it. Ask again rather than write a
   relative one. The folder is never the project's `data/` or a folder in it (`run.R`
   stops on that): `data/` holds the project's own reference files.
5. Which catalog: the global one, or a data steward's host?

Do not ask about populations, estimands, outcomes or outputs. Those belong to a
question, later.

## 2. Git

- **An empty folder**: `git init`, one commit before the run of item 9 and one when setup
  is done. A folder holding
  only the `.claude/settings.json` that installing the plugin for the project wrote is
  empty too: commit that file with the rest.
- **A clean Git repository**: work in it, one commit per step below.
- **Uncommitted changes**: stop. Ask the user to commit or set them aside first.
- **Files but no Git**: stop and ask the user how to proceed.

Add no remote and push nothing unless the user asks. A runner project's remote, the
runner's own repository, comes with the first batch (`research` skill).

## 3. What setup writes

```text
AGENTS.md  RESEARCH.md  project_data.json
run.R                 MONA: the batch script
runner.toml           a runner server: the jobs and the gate pins
air.toml  jarl.toml   formatting and linting
rproject.toml  rv/  rv.lock  .Rprofile    a runner server: the packages
src/       flat, text only: what runs on the server
data/      flat, text only: reference files the project writes (when it has one)
tests/     local tests on small fixtures
questions/ one ticket per research question (added later, by the `research` skill)
reports/   local scripts that make tables and figures from an export (when it has one)
output/    mock tables; MONA: also a run's export, review copies, manifest, diagnostics (ignored)
results/   approved exports: MONA by date, committed; runner by run, ignored but for
           manifest.json
.regkit/   mock rules (committed); mock data, keys, staging, output, cache, exports (ignored)
```

1. **`RESEARCH.md`**, from [template/RESEARCH.md](template/RESEARCH.md): the user's
   answers, half a page. Leave what is not known as "not decided".
2. **The catalog.** For a data steward's host, follow the `catalog-search` skill's
   `references/data-stewards.md`. The global catalog needs nothing.
3. **The pipeline**, copied unchanged from [template/src/](template/src/):
   `src/pipeline.R`, `src/inputs.R`, `src/disclosure.R`, `src/staging.R`. Then, by where
   the project runs:
   - **MONA:** [template/run.R](template/run.R) and `src/review.R`. Set `DATA_DIR` in
     `run.R` to the absolute folder from question 4, with forward slashes (never a
     relative path), or leave it empty until the data is delivered. Later edits are only
     `DATA_DIR` once the data is delivered, `PACKAGES` when the project adds a package,
     and `MEMORY_GIB` or `TEMP_DIR` for a large `describe_data.R` run (`project-data`
     skill).
   - **A runner server:** [template/runner.toml](template/runner.toml) and
     `src/make.R`, the job. No `run.R`, no `src/review.R`, no `export_gate.R` and no
     `src/approved.txt`: the runner runs the gate itself and keeps the approvals.
4. **The pinned files**, in `src/`, copied byte for byte from [pinned/](pinned/), which
   ships them with this plugin: `cell_key.R`, `aggregates.schema.json` and
   `aggregates-min10.policy.json` always, and on MONA `export_gate.R` too. Never fetch
   them from the network, and never edit one. On MONA, check each file's SHA-256 against
   `PINS` in `run.R`; on a runner server, the schema's and the policy's against `[gate]`
   in `runner.toml`. If one differs, stop and report it: never edit a pin to match. The
   files' versions are the plugin's, not the catalog release's. A gate reads only the table
   file these pins hold, byte for byte: when a plugin update changes it, an older project is refused
   until it moves ([export-gate.md](../research/references/export-gate.md), "Schema
   migrations"; [UPGRADING.md](../../UPGRADING.md) for the steps). A project's
   `regkit_version` records the release its order was written against; the local tools
   are always the latest release ([references/local-tools.md](references/local-tools.md)).
5. **R tooling.** None of it goes to MONA.
   - **Packages on MONA's template** need no package manager and no lockfile: MONA
     installs them from its own mirror, in the versions it holds. Here they go into the
     user's personal library, from a repository with ready-made packages:

     ```sh
     Rscript -e 'lib <- Sys.getenv("R_LIBS_USER"); dir.create(lib, recursive = TRUE, showWarnings = FALSE); .libPaths(lib); p <- setdiff(c("targets", "arrow", "jsonlite", "openssl", "data.table", "haven"), rownames(installed.packages())); if (length(p)) install.packages(p, repos = "https://packagemanager.posit.co/cran/latest")'
     ```

     On Linux the repository is
     `https://packagemanager.posit.co/cran/__linux__/<codename>/latest`
     (`VERSION_CODENAME` in `/etc/os-release`). Where it has nothing ready-made for the
     machine (Debian on arm64), `arrow` compiles for 20 minutes or more: run the command
     in the background, with `MAKEFLAGS=-j8` before it. Do this before the first
     `Rscript run.R`: it installs a missing package itself, which fails where R names no
     repository. `duckdb`, which `describe_data.R` needs, is left out until the data is
     delivered, since it can take as long again. When it already is (question 4), add
     `"duckdb"` to the command and to `PACKAGES` in `run.R`.
   - **A runner server** builds its environment from a lockfile, so a runner project
     keeps its packages with [rv](https://github.com/A2-ai/rv): read
     [references/runner-setup.md](references/runner-setup.md), "R tooling", before
     `rv init`. The library must be for the server's R minor, from repositories the
     server allows.
   - A run is a mock run unless it is told otherwise: `Rscript run.R` locally on MONA's
     template, `reg-run local pipeline` on a runner's. Add no mode line to `.Rprofile`.
   - Formatting with [air](https://posit-dev.github.io/air/) and linting with
     [jarl](https://jarl.etiennebacher.com/): copy [template/air.toml](template/air.toml)
     and [template/jarl.toml](template/jarl.toml). Both leave the pinned files,
     `describe_data.R` and `rv/` alone.

   `air` and `jarl` are optional: if one is missing, say so and go on without it. Do not
   install them yourself. Every project needs `reg-mock` for its mock data, and a runner
   project also `reg-run` and `reg-export-gate`:
   [references/local-tools.md](references/local-tools.md) has the check and the install
   command. A project that already has a package manager (rv, renv, its own `.Rprofile`)
   keeps it; with an `rproject.toml`, that file and `PACKAGES` in `run.R` name the same
   packages, or a mock run stops.
6. **`.gitignore`**, from [template/gitignore](template/gitignore), and the empty
   `tests/` and `.regkit/` folders, keeping its last block (`results/*/`) only for a
   runner project. Add to an existing `.gitignore`; do not replace it. Everything
   in `.regkit/` but `mock/` stays out of Git: mock data, mock keys (`keys/`) and their
   marker `cell_keys.made`, which `reg-run local` and `run.R` write into the working tree.
   A project that writes its own `.gitignore` must cover all of them, the marker too.
   On a runner project also copy [template/gitattributes](template/gitattributes) to
   `.gitattributes` (add to an existing one): the runner leaves `export-ignore` paths out
   of a run, so `.regkit/mock/answers/` stays out of the start review.
7. **`AGENTS.md`**, from [template/AGENTS.md](template/AGENTS.md), with the project's
   values filled in and only what applies where it runs: the batch section (MONA's with its
   project number and code folder, or the runner's with the project's name), and that
   side's files and tools in "Layout", "Commands" and "Pins". It holds
   pointers, not explanations: keep it that short. If the project already has an
   instructions file (`AGENTS.md` or `CLAUDE.md`), add to it; do not replace it or
   write a second one.
8. **The runner session stays with the human** (a runner project only). reg-run's folder
   (`~/.config/reg-run` by default; the human's `reg-run config-dir` prints it) holds the
   tokens of the human's session: an agent never reads, lists or sends anything in it.
   Write the `permissions.deny` rules that make Claude Code refuse the folder, and set the
   runner's address, as [references/runner-setup.md](references/runner-setup.md), "The
   runner session", says.
9. **A run of the empty pipeline**, so that a fault in the setup (packages, pins, the
   gate) shows now and not at the first analysis. Make the empty folder
   `.regkit/mock-data/`, commit what is written (`reg-run local` needs a commit) and run
   `Rscript run.R` (MONA) or `reg-run local pipeline` (a runner). The gate passes, with no
   rows in any file: `run.R` ends with its `SOURCE ID` and `BASELINE` lines, `reg-run
   local` with `awaiting_review`. Fix a failure before going on. When a tool it needs is
   missing, say which, and that this run remains. An existing project with code of its own
   in `src/`, a ported `targets` project and a project of row-level files only skip it.

Projects use R: the template is R, and reads Parquet files. The toolkit supports no
other language. If the user's analysis is in another language, say so before writing
anything.

### A project whose product is row-level files

On a runner server a project can build row-level files that stay there, a dataset other
projects read, rather than export aggregates. Items 3 to 5 above then change: first read
[references/runner-setup.md](references/runner-setup.md), the section of this name.

## 4. An existing project

Do the same steps around the code that is there, in dialogue with the user:

1. List the code files and what each does. Propose where each goes: what runs on the
   server into `src/` (flat, no subfolders; one file per question, a few shared area
   files, each listed in `SRC_FILES` in `src/pipeline.R`), reference files the project
   wrote into `data/`, tests into `tests/`, the rest left alone.
2. Agree on the plan before moving anything. Move one group at a time, fix the paths the
   move breaks, and commit each step.
3. Do not rewrite an analysis. Wiring existing code into `src/pipeline.R` and the
   disclosure stage is work for the `research` skill, one analysis at a time.

An existing `targets` project moving to a runner server need not move at all:
[references/porting-targets.md](references/porting-targets.md) says how `runner.toml`
points at its `_targets.R`, its `_targets.yaml` projects, shared caches and
mock inputs for another project's output. Submodules do not move: the runner leaves them
out, so the reference says to vendor them.

Never delete a file the user has not agreed to delete.

## 5. Hand over

Setup ends with the data, in this order:

1. The `project-data` skill writes `project_data.json`. If the data is delivered, it
   starts from `describe_data.R` run through the export gate on the server; if
   not, from the first order.
2. The `mock-data` skill writes mock files shaped like the delivery, in
   `.regkit/mock-data/` laid out as the server's input folder is.

Then report: what was written, whether the empty pipeline passed, what is still missing
(an empty `DATA_DIR`, an undecided part of `RESEARCH.md`), and that the `research` skill
takes the first question. No analysis has run yet, and nothing in the folder has been
checked against real data.
