# The human's side of a runner project

For the researcher and the server's human. The agent tells them what applies; it never
runs these commands itself. The rest of the runner is in [runner.md](runner.md), and how
to set up a server in [runner-server.md](runner-server.md).

## Connecting

`reg-run connect <server>` keeps one ssh connection to the server open and logs your
browser in (`--no-open` opens no browser). Leave it running while you or the agent work
with the server. Only a logged-in browser can approve.

While it runs, reg-run's folder (`reg-run config-dir` prints it) holds the keys to the
run pages, the logs and your git remote. Do not sync it to another machine.

The login must be one ssh completes without typing: a key in the ssh agent, a security
key, or a Secure Enclave / Touch ID agent key. A server that asks for a password or code
is refused: "<server> asks for a password or code; reg-run connect needs a login ssh can
complete without typing: a key in your ssh agent, a security key, or a Secure Enclave /
Touch ID agent key". A key waiting for a confirmation on the laptop is announced
("confirm the login to <server> on your laptop"); one that does not sign within 60 s
leaves `connect` "waiting for your key", and Enter there tries again.

A login that needs no human (a plain key in the ssh agent, a key file without a
passphrase, a Kerberos ticket) gives any process of the user a shell on the server,
whatever reg-run does. For a data server, use a login that asks on each use: a security
key, a Secure Enclave / Touch ID agent (Secretive, 1Password's SSH agent) set to ask on
every use, or `ssh-add -c`; and set no `ControlPersist` or `ForwardAgent` for it.

If an `sk-ecdsa` key held in the macOS Secure Enclave is not offered over IAP, adding
`SecurityKeyProvider /usr/lib/ssh-keychain.dylib` and `IdentityAgent none` to that
host's `~/.ssh/config` block worked in one tested setup; `IdentityAgent none` stops ssh
using any agent key for that host.

## The browser

Approve in a browser profile of its own for the runner, with no extension that reads all
sites and no AI agent mode: such an extension reads the review pages and could approve
while the human browses. `connect` opens the default browser, so for that profile run
`reg-run connect <server> --no-open`, then `reg-run open <server> --no-open`, and open
the login page it prints in that profile, within a minute.

## Reviewing a run

The gate has checked every table; the review covers what a program cannot judge. Before
you approve:

- **The right run.** The page shows the commit and branch, and the approved release it
  compares with. If that release is not the one you expect, or none is named, read every
  row.
- **Warnings.** Where the job's log has a `TARGETS WITH WARNINGS` line that names steps,
  their results are suspect: do not approve until the cause is known.
- **New keys.** After a new key epoch (`reg-run keys new-epoch`) since the last approved
  release every count has new noise, and someone with both exports can compare them and
  come closer to the true counts. The page does not show the epoch: if you did not ask for
  new keys and one was started, find out why before you approve.
- **What to read.** Open each table and read its new, changed, removed and flagged rows,
  the flagged ones of an unchanged table too: a flag can be new although the values are
  not. Unchanged means equal to what was approved before, not approved again.
- **What to check.** Go through the list on the review page: figures that give a group's
  exact size back, one person's value, the groups behind a regression term, a household's
  or workplace's value without its number of units, one small group across many tables,
  and what each flag means.

When you reject, say in the note which table and which check, never a value.

## The git remote

Once per project folder, `reg-run remote <server> <project>` adds the human's git
remote, named after the server, whose credential comes from reg-run. A push to it needs
`connect` running: without it git says `Failed to connect to 127.0.0.1 port 7650`.

## Packages

Run it after `env_missing`, or for a commit that adds or changes `rv.lock`.
`reg-run packages <server> <project> <ref>` shows its preview through `connect` when it
runs, then opens its own session for the install (one login after the yes); without
`connect` it opens that session first (`submit`, `wait` and `cancel` need `connect`
running). If no run is running, it holds the queue until the sync finishes; if runs are
running, it lists them and asks whether to **continue now** (no queue hold: live runs
keep running and queued runs start as usual, while a run needing the environment being
built waits for the sync), **wait** until they finish, or **stop** (a non-interactive
call waits).

### Git dependencies

A package the lockfile pins to a git commit (`source = { git = ..., sha = ... }` in
`rv.lock`) is never fetched from its URL on the server: the sync reads it from the
runner's own repository of that URL, which the server's admin names in the server config
(`[git_dependencies.<name>]` with the URL as `rv.lock` writes it). `reg-run packages`
lists each git source (package, URL, commit) with the package changes and checks that
the server holds each commit before it asks. A commit the server lacks is pushed from a
local clone that holds it, after a y/N: the one `--git-source <package>=<path>` names,
or a folder beside the project named after the package or the repository. Without one it
stops with the command to run. A URL the server config does not name stops it too: the
server's admin adds it.

A dated package-manager snapshot (a repository URL with a date, such as
`.../cran/2025-06-01`) makes `rv upgrade` change nothing until that date in
`rproject.toml` moves.

## Updating the server

`reg-run update <server>` moves the server's reg-run and gate to the latest release,
after one y/N at a terminal (an agent cannot run it). It needs the GitHub CLI (`gh`),
signed in, on the laptop. It pins the new gate on the server
and restarts or reloads the runner, checks which reg-run runs, then prints the undo
command (`reg-run update <server> --rollback`, which puts back the reg-run and gate that
update replaced) and `connect`. A run awaiting review under the old gate can then not be
approved (`gate_changed`): resubmit it. A job running during the update is gated under
the new gate, unless its `[gate]` no longer matches the server's files: it then ends
`gate_config_mismatch` without an export. The server's gate is pinned by
`reg-run gate pin <binary>` on the server, never in its config; `reg-run gate` there
prints the pin. A server human who installs a gate by hand uses the same command.

## Caches

A job's cache (`$REG_CACHE`) is the folder `<state>/stores/<project>/<cache name>` on the
server, one for every branch, `main` included; `<state>` is the server config's `state`.
The run page gives each run's path. Which cache a run uses, and when a trial's is removed
on its own, is in [runner.md](runner.md), "The cache".

**Deleting:** the run list and each run page link to the project's caches page: each
cache's size (measured when a run ends), last run, branch and date, when it is removed,
the free disk space, and Delete. Delete asks you to confirm, is refused while a queued,
awaiting-start or running run names the cache, and cannot be undone.

A cache is a folder, never a link: a run whose `stores/<project>` or
`stores/<project>/<cache>` is a symlink ends `runner_error`, and the job's log says so. To
keep a project's caches on another disk, mount it at `stores/<project>`.

If you put another folder at a cache's name just as it is removed, the runner does not
delete yours: it stays under `stores/<project>/.gone-…`, and the server's log says where.
Move it back yourself.

**Starting a new name from existing results:** with no run of the project queued, awaiting
start approval or running, `cp -a stores/<project>/<cache> stores/<project>/<new>` (the
new folder must not exist). The copy's `format = "file"` targets still point at the
original: the copy reads the original's files, and computes such a target again when its
file changes or goes.
