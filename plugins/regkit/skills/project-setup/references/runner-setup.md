# Setting up a runner project

For a project on a server with the toolkit's runner (`reg-run`); a MONA project needs none
of this. The numbered items are those of the skill's "What setup writes"
([SKILL.md](../SKILL.md)). Read "R tooling" before item 5, "The runner session" at item 8,
and "A project whose product is row-level files" before item 3 when the project is one.

## R tooling

Packages go through [rv](https://github.com/A2-ai/rv). If `rv` is not installed, say so
and ask the user to install it from its page. In the project folder:
`rv init --add targets --add arrow --add jsonlite --add openssl --add data.table --add haven`,
then `rv sync`.

- Add `-r <minor>` to `rv init`, the server's R minor (question 3): a library is per minor,
  so changing it later syncs everything again.
- `rv init` takes its repositories from R's `repos` option; when that is empty it writes
  `repositories = []` and the sync fails. Before `rv sync`, list in `rproject.toml` only
  repositories the server config's `hosts` allow (ask the user), such as
  `repositories = [{ alias = "PPM", url = "https://packagemanager.posit.co/cran/latest" }]`:
  another one fails the server's sync.
- `arrow` may compile from source (seen on Linux arm64), which takes 20 minutes or more:
  run it in the background, as `MAKEFLAGS=-j8 rv sync`. `duckdb`, which `describe_data.R`
  needs, is left out until the data is delivered, since it can take as long again. When it
  already is (question 4), add `--add duckdb`.
- Commit `rproject.toml`, `rv.lock`, `rv/scripts/` and the `.Rprofile` rv writes.
- `runner.toml`'s `[environment]` names `rv.lock` and the library `rv/library`.
- `r_version` in `rproject.toml` and `rv.lock` must be the server's
  R minor (the `-r` above): its sync needs an installed R of that minor. The laptop needs
  that minor before the first sync, and for
  mock runs (rig or the platform's installer) and `rv` on its `PATH`; the server
  config's `path` must include rv's folder. Set the job's `cpus` and `memory` in
  `runner.toml` from question 3: the template's are refused `over_budget` by a
  smaller server. The server's human also installs the system libraries the packages
  need (the `research` skill's `references/runner-server.md`).

## The runner session

While `reg-run connect` runs, reg-run's folder holds the session's tokens: one opens the human socket
(the pages and logs, and a browser's login), the other the human git remote. An agent
never reads, lists or sends anything in that folder; `submit`, `wait` and git use the
agent address with no token. The folder is what `reg-run config-dir` prints:
`$XDG_CONFIG_HOME/reg-run` when that is set to an absolute folder, else
`~/.config/reg-run`. Write `.claude/settings.json` (merge into an existing one) so
Claude Code refuses the default folder, for every collaborator on it:

```json
{
  "permissions": {
    "deny": [
      "Read(~/.config/reg-run/**)",
      "Bash(*.config/reg-run*)"
    ]
  }
}
```

Then set `REG_RUN_URL` on this machine, never in the committed file, as the `research`
skill's `references/runner.md`, "Setting up the remote", says.

Your own environment may differ from the shell the human runs `connect` in, so do
not resolve the folder yourself: ask the human to run `reg-run config-dir` in that
shell (in Claude Code, `! reg-run config-dir`, which puts its output here). It prints
the folder, and on a second line the folder's real path when a symlink leads there
(a `~/.config` linked into a dotfiles repository). For each printed path that is not
the default folder, write its pair to `.claude/settings.local.json` (per user: merge
into an existing one, and keep it in `.gitignore`): `Read(/<path>/**)`, where a
leading `//` is the filesystem root to Claude Code, and `Bash(*<its last two path
parts>*)`. For `/x/conf/reg-run` that is `Read(//x/conf/reg-run/**)` and
`Bash(*conf/reg-run*)`. The committed file cannot follow one user's setup: tell the
human that each collaborator with another folder or a linked one does the same on
their own machine. When `reg-run` is not installed yet, write the default pair only
and tell the user to rerun this step (item 8) after installing it.

The `Read` rule also covers Grep, Glob and the file commands Claude Code can parse.
The `Bash` pattern matches the command text only, so it stops an accident (reaching
for a token after a 401), not a deliberate one: a path built another way (`cd` into
the folder, a variable) evades it. The `Read` rule and the skill's rule are the main guard.
Codex has no per-project
equivalent: its path read-deny (`deny_read`) is set in the human's own
`requirements.toml`, not in the project, so say so to a Codex user and tell them not
to give the agent that folder.

Tell the human which ssh login to use and to approve in a browser profile of its own
(the `research` skill's `references/runner-human.md`, "Connecting" and "The browser").
An agent outside a sandbox runs as the human and reaches what the human does while
`connect` runs (the folder, both local ports, the browser): these rules stop accidents,
not a determined agent; the sandbox is the boundary.

## A project whose product is row-level files

On a runner server a project can build row-level files that stay there, a dataset other
projects read, rather than export aggregates. Its build job declares `export = false` in
`runner.toml` and writes into `$REG_OUTPUT`, the project's output folder, kept across
runs; it gets no `$REG_EXPORT` or `$REG_KEYS`, no gate runs, and a job that succeeds ends `finished`.
`runner.toml` declares `output = true` at its top level (before any table): without it
no run gets `$REG_OUTPUT`. In a mock run `$REG_OUTPUT` is `.regkit/output/`.

Items 3 to 5 of the skill's list then change:

- **The pipeline.** The build job has its own targets script, `src/build.R`, laid out as
  `src/pipeline.R` but sourcing only `inputs.R` and the project's own files, with no key
  step, no `release` and no `staged`: its last target writes the new version into
  `$REG_OUTPUT` (below), with `cue = targets::tar_cue(mode = "always")`. The job runs
  it through the template's runner: `run = "Rscript src/make.R src/build.R"`, `validate`
  naming `src/build.R` in place of `src/pipeline.R`, and `export = false`.
- **The gate, only for an exporting job.** `[gate]`, the pinned `cell_key.R`, schema and
  policy, `src/pipeline.R` with `disclosure.R` and `staging.R`, and `reg-export-gate` on
  the laptop are needed only when a job of the project still exports (the default
  `export = true`). A project whose every job has `export = false` leaves them all out.

The server's human sets `output` for the project in the server config and, for each
project that reads the files, links an entry of that project's data folder to the output
folder (or to a subfolder in it), then reloads the runner; the runner then never runs the
two projects at once.

The runner keeps no versions of the output folder: the project does. Build each version
into a new subfolder, compare it with the previous one, then point a `current` link at it
in one step (`ln -s <new> current.tmp && mv -T current.tmp current`), never overwriting
files a reader may be reading, and remove old versions. A second job with the default
`export = true` may send the comparison's statistics through the gate.
