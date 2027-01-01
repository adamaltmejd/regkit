# regkit

Agent plugin for working with Swedish administrative register microdata (SCB,
Socialstyrelsen, and other holders). It declares the hosted catalog MCP server and
bundles five skills:

  | Component                    | Purpose                                                                                                                                             |
  | ---------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
  | `catalog` MCP server         | The hosted global register metadata catalog, `https://regkit.se/mcp`. A data steward's catalog is added per project (below).                 |
  | `catalog-search`             | Skill: how to query variables, value codes and schemas with the catalog tools.                                                                      |
  | `project-data`               | Skill: a project's `project_data.json`, as a data order or written from a summary of delivered data, and questions about it.                        |
  | `mock-data`                  | Skill: local mock data shaped like the project's delivery, with `reg-mock`.                                                                         |
  | `project-setup`              | Skill: sets up a project folder, new or existing: research spec, run script, pipeline layout, pinned export gate, agent instructions.               |
  | `research`                   | Skill: the work in a set-up project: questions, analyses, mock runs, batches for MONA or another server, and importing approved results.            |

Projects are written in R. The catalog tools need nothing beyond the plugin. Mock data
needs the `reg-mock` binary, and a project's pipeline and export gate need R where they run; a project on a private server with the
toolkit's runner also needs the `reg-run` and `reg-export-gate` binaries ("Local tools"
below). Locally the project template uses [air](https://posit-dev.github.io/air/) for
formatting and [jarl](https://jarl.etiennebacher.com/) for linting. A project on a
private server keeps its packages with [rv](https://github.com/A2-ai/rv); a MONA project
installs them into your own R library.

A release can change what a project's files must hold: [UPGRADING.md](UPGRADING.md)
says what an existing project changes.

## Install

The plugin ships with the toolkit's releases and has their version: both clients install
it from the tag `plugin`, which each release moves.

### Claude Code

In a terminal:

```sh
claude plugin marketplace add adamaltmejd/regkit --sparse .claude-plugin plugins/regkit
claude plugin install regkit@regkit
```

The tools appear as `mcp__plugin_regkit_catalog__<tool>`, and the skills as
`/regkit:<skill>`.

### Codex

In a terminal:

```sh
codex plugin marketplace add adamaltmejd/regkit --sparse .agents/plugins --sparse plugins/regkit
codex plugin add regkit@regkit
```

### First step

Open your agent in an empty folder, or in the folder of a project you already have, and
write "Set up a register project". In Claude Code you can also type
`/regkit:project-setup`.

### Update

```sh
claude plugin marketplace update regkit && claude plugin update regkit@regkit
codex plugin marketplace upgrade && codex plugin add regkit@regkit
```

Codex needs the `add`: `upgrade` alone can report an older plugin as up to date.

### Local tools

`reg-mock`, `reg-run` and `reg-export-gate` always run at the latest release. The catalog
works without them. They run on Macs with Apple silicon and on Linux (x86_64 and arm64);
install them with [Homebrew](https://brew.sh):

```sh
brew install adamaltmejd/tap/regkit
```

and update them with `brew upgrade regkit`. An agent tells you these commands; it does
not run them itself. A sandboxed agent without access to GitHub cannot install the
tools, so install them before it starts. On Windows, use WSL and install with Homebrew
there.

Without Homebrew, ask the agent to run the plugin's installer, which puts them in
`~/.local/bin` and checks each download against the release. On any other platform, such
as an Intel Mac, build them from a checkout (`cargo build --release -p <tool>`).

In Claude Code the plugin checks for updates when a session starts and says what is behind
or missing; `REG_NO_UPDATE_CHECK=1` turns that off.

Without Homebrew and without the plugin, download the binaries for your platform from the
[latest release](https://github.com/adamaltmejd/regkit/releases/latest),
check each against its line in the release's `SHA256SUMS`, make it executable and drop the
version and platform from its name.

## Data stewards

The default catalog is the global one. A data steward runs its own at
`https://<steward-host>/mcp`, which adds its holdings and writes the MONA order file.
Tell the agent, for example "use the plugin with the `<steward-host>` steward"; it adds
the catalog to the project as `steward-catalog`, not to your machine. Some stewards need
a password or service token: see
[data-stewards](skills/catalog-search/references/data-stewards.md).

## Scope

The toolkit targets Swedish register-based work generally — research, report writing,
statistics production — not only MONA. The catalog holds structural metadata (registers,
variables, value codes, documentation), not microdata.

## Personal data

MONA contains personal data. No agent runs on MONA, and row-level data never leaves it:
only aggregates that pass the export gate and a human's review. The plugin never handles
row-level data, and the catalog holds none. Queries go to the catalog server the agent calls;
see [PRIVACY.md](PRIVACY.md).

## Support

Source code and issue tracker:
[adamaltmejd/regkit](https://github.com/adamaltmejd/regkit)

If the plugin behaves unexpectedly or the documentation is unclear, please file an
issue.
