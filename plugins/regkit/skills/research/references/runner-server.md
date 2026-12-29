# Setting up a runner server

For the person who sets up and owns a server that runs `reg-run serve`. Follow the steps
in order, on the server, logged in as the account the runner will run as. Installing R
and system libraries, and making folders outside your home, may need `sudo`; nothing else
does. What you do later, from your laptop, is in [runner-human.md](runner-human.md).

Choose the account first. Everyone who runs `reg-run connect` logs in to it over ssh,
jobs run as it, and it reads the data. The runner does not isolate a job from the
account's other files.

## 1. Install the tools

The server needs Linux of Ubuntu 24.04's age or newer (x86_64 or arm64), `git` 2.40 or
later, and two programs from the
[latest release](https://github.com/adamaltmejd/regkit/releases/latest): `reg-run` and
`reg-export-gate`. Download the two files for your platform and `SHA256SUMS` (on the
laptop, if the server has no internet access, then copy them over), and in their folder:

```sh
sha256sum -c --ignore-missing SHA256SUMS
mkdir -p ~/.local/bin
install -m 755 reg-run-x86_64-unknown-linux-gnu ~/.local/bin/reg-run
install -m 755 reg-export-gate-<version>-x86_64-unknown-linux-gnu ~/.local/bin/reg-export-gate
```

`connect` runs `reg-run` over ssh, where `~/.local/bin` is usually not on `PATH`. Put this
line at the top of `~/.bashrc`, above any line that stops for a non-interactive shell:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

Check it from the laptop: `ssh <server> reg-run --version` prints the version.

## 2. Install what the jobs need

For R projects:

- **R** of the minor version the projects' `rproject.toml` and `rv.lock` name
  (`r_version = "4.5"` needs an R 4.5).
- **[rv](https://github.com/A2-ai/rv)**, which builds each project's packages. Without it
  on the config's `path` (step 3), R warns "rv is not installed!" and finds no packages.
- **System libraries.** `reg-run packages` ends `sync_failed` when a package needs a
  library the server lacks (or a newer glibc), and its log names each one (`igraph` needs
  `libglpk.so.40`, Ubuntu's `libglpk40`). Install it and run `packages` again. The check
  uses `ldd`, which must be on the config's `path`.

## 3. Write the config

`reg-run config-dir` prints the config folder, usually `~/.config/reg-run`. Make it
(`mkdir -p -m 700`), and write `server.toml` there. Change every path and name:

```toml
# The runner's own folder: code, runs, caches, cell keys. It makes it. Fixed while it runs.
state = "/srv/register/reg-run"
# The PATH of every job and package build: R, rv and ldd must be on it.
path = "/home/runner/.local/bin:/usr/local/bin:/usr/bin:/bin"
# Days a run's logs and working files are kept, and an export waits for its review.
retention_days = 90

# What all runs together may claim. A job that asks for more is refused.
[budget]
cpus = 32
memory = "200G"

# One block per project. The name is lowercase letters, digits and hyphens.
[projects.commuting]
# The export gate's rules: a name the gate ships, or the absolute path of your own file.
# Both or neither; with neither, no job of the project can export.
schema = "aggregates"
policy = "aggregates-min10"
# The data the jobs read.
data = "/srv/register/commuting"
# Optional: a folder for row-level files that stay on the server.
output = "/srv/register/commuting-output"
# A human approves each start. This is the default.
start_approval = true
# The server accounts that may approve exports: the account `connect` logs in to.
reviewers = ["runner"]

# Optional: what a job's exit code tells the agent, for codes 10 to 29.
[projects.commuting.messages]
10 = "promoted"
20 = "input-missing"

# How the project's packages are built. Leave it out for a project without any.
[projects.commuting.environment]
toolchain = "R 4.5.1"
sync = ["rv", "sync", "--locked"]
library_var = "R_LIBS"
# The package repository's host, and every host it sends downloads on to.
hosts = ["packagemanager.posit.co", "rspm-sync.rstudio.com"]

# Optional: a package the lockfile takes from a git repository, by the URL in rv.lock.
[git_dependencies.panel-tools]
url = "https://git.example.org/panel-tools.git"
```

- **Paths** are absolute and written out: no `~`, no variables, no trailing `/`. No part of
  the path of `state`, `data` or `output` may be a link. Keep `state` short: the runner puts
  sockets in it, whose paths have a length limit.
- **`data` and `output`** are folders you make. Give the account read access alone to
  `data`: the runner does not enforce it. `output` lies outside `data` and `state`.
- **`hosts`**: Posit Package Manager sends downloads to `rspm-sync.rstudio.com`. A missing
  host fails the package build. The repository in the project's `rproject.toml` must be on
  the list.
- **`start_approval = false`** lets code nobody has read run on the server. Read "Start
  approval" in [runner.md](runner.md) before you choose it.
- **`messages`** reach the agent without a review: say what the job did, never what the
  data showed ([runner.md](runner.md), "Job messages").

## 4. Pin the export gate

```sh
reg-run gate pin ~/.local/bin/reg-export-gate
```

The runner checks every export with exactly this file and does not start without one.
`reg-run gate` shows it. Do not replace the file afterwards: step 6 says how to update.

## 5. Start the runner

Run `reg-run serve` once in the terminal. It prints two socket paths when it is up, or
what is wrong with the config. Stop it with Ctrl-C, and let systemd keep it running: write
`~/.config/systemd/user/reg-run.service`

```ini
[Service]
ExecStart=%h/.local/bin/reg-run serve
Restart=on-failure
# A restart stops the runner only; running jobs go on.
KillMode=process

[Install]
WantedBy=default.target
```

and turn it on:

```sh
loginctl enable-linger
systemctl --user daemon-reload
systemctl --user enable --now reg-run
systemctl --user status reg-run
```

Without `enable-linger` the runner stops when you log out. Keep the name `reg-run`, the
path and `KillMode=process`: `reg-run update` refuses another setup. On a server without
systemd, start it by hand or from an `@reboot` line in `crontab`.

Then, on the laptop, `reg-run connect <server>` opens the run list in your browser.
Approve in a browser profile with no AI agent mode, and never let an agent open the review
page ([runner-human.md](runner-human.md), "The browser").

## 6. Later

- **After a change to `server.toml`:** `systemctl --user kill -s HUP --kill-who=main reg-run`
  makes the runner read it. If the file has a mistake the runner keeps the old config and
  says why in its log (`journalctl --user -u reg-run`). A change to `state` needs a restart.
- **Updates:** run `reg-run update <server>` on the laptop
  ([runner-human.md](runner-human.md), "Updating the server"). It moves both programs and
  the pin together.
- **A new project:** add its block, make its folders, and have the runner read the config.
  The researcher then pushes the code and runs `reg-run packages`.
