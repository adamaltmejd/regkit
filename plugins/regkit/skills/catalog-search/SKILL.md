---
name: catalog-search
description: Query Swedish register metadata (SCB, Socialstyrelsen and other holders)
  through the catalog MCP tools. Use when answering questions about Swedish register
  data — variable definitions, value codes, register schemas, column names, or how data
  is structured across registers and years, or when the user asks to use the plugin
  with a data steward's catalog.
---

# Register metadata queries

The plugin's `catalog` MCP server answers questions about Swedish administrative
registers from the published global catalog (`https://regkit.se/mcp`). Some CLIs name it
`regkit_catalog` and load its tools on demand: look for them before reporting them
missing.

A project whose data comes from a data steward also has the steward's catalog, as its own
`steward-catalog` server with the same query tools (not `feedback`):

- Use `steward-catalog` for what the steward holds, and `catalog` for data outside that.
  Say which catalog each fact came from. A `project_data.json` names its own catalog in
  `catalog` (`project-data` skill).
- A steward answers only for its holdings (plus the shared classifications, value sets,
  codes and documents). `not_found` there means nothing orderable is held under that
  reference, not that the steward lacks it: ask the steward.
- A held table marked `not_orderable` is never entered as a manual source.

To add a steward's catalog, read [data-stewards.md](references/data-stewards.md). `show`
with no `ref` lists a catalog's providers. A catalog holds structural metadata
(registers, tables, variables, value codes, documentation), not microdata.

## Tools

The tools' own descriptions say what they return and take. This is which one to ask:

- `search`: where is a concept, a word or a code? Start here ("Workflow" below).
- `show`: what is this register, table, variable, set or classification? No `ref` lists
  the providers, `class` the classifications.
- `values`: which codes, with what labels? For a variable give `ref` with `period` (and
  `table`); for a classification give one version as `classification` (`show` of
  `class/<family>` lists them).
- `segments`: how did a variable's column change: name, type, value set, table? A row has
  `state` only where it is not clear (`ambiguous` or `preliminary`).
- `coverage`: which years, with what gaps? Very long for a register or a table: ask about
  a variable, or read a table's `period` from `show`.
- `schema`: which columns does a table have in a year? Its `diff` compares two periods and
  is very long for a wide table.
- `resolve`: which variable is this column of a data file? Always pass `register`, found
  by `search` with `type: register`: without it `kon` or `FodAr` matches 20 to over 100
  variables. The years of each match tell an `ambiguous` name apart.
- `graph`: what came before a variable, table or register, and what is it made from?
- `docs`: what does the provider's documentation say? Few registers have documents (LISA
  has most), and an empty list means the catalog has none, not that none exist. For a
  register with many, use `docs_search` with `register` and `q`: `docs_related` is very
  long there.
- `order`: is a `project_data.json` right, and what does it order? For a project file on
  disk, see the `project-data` skill, step 8 of "Drafting a project".

**Sensitive data.** `segments` may mark a variable `sensitive`, and `order` lists the
ordered ones that are marked. The marking is incomplete: a false or absent `sensitive`
does not mean the variable is not sensitive. Never tell a user that a variable or an
order holds no sensitive personal data on the strength of it.

## Conventions

- **Refs.** A `ref` is an FQID (`scb/lisa`, `scb/lisa/kon`) or a bare name: a register,
  table or variable name, matched case-insensitively; a slug matches only where it is
  also the name. A bare name that matches several entities fails with `ambiguous_ref`;
  repeat the call with one of the candidates' FQIDs.
- **Periods.** `period` takes `2019`, `2015..2019`, `2019-03`, `2019-Q1`, `2019-H1`,
  `2019-01-01..2019-06-30`, a school term (`HT2019` is July to December 2019, `VT2019`
  January to June) or a school year (`LA2019` is July 2019 to June 2020). `diff` takes
  `from` and `to` in the same grammar.
- **Reading years.** A period with `start` and `end` ends the day before `end`: `end`
  2025-01-01 means through 2024, and `end` null that no end is stated. Written
  `2011..2024`, the last year is included. `values` writes each `period` in the
  grammar above, as fine as the table is delivered: `2000-05,2000-11` is those two months,
  not the year.
- **Paging.** Open-ended lists return `{"items": [...], "next_cursor": ...}`. Pass
  `next_cursor` back as `cursor`; `limit` defaults to 50 (max 200).

## Responses

A successful call returns `{data, meta}`. `data` is the result; `meta` names the
`api_version` (the API's), the `project_schema_version` (the `project_data.json`
`schema_version` this server's `validate` and `order` admit), the catalog `generation`
and the `catalog_version`, the release the server runs.

A failed call is an MCP tool error carrying `{error, meta}`, where `error` is
`{code, class, message, remediation, fields}`. Act on `code` and follow `remediation`.
These need more than that:

- `not_found` on a steward's catalog: see above.
- `ambiguous_ref`: `fields.candidates` lists the FQIDs to choose from.
- `table_is_register`: the ref is a register with named tables; pick one from
  `fields.tables`.
- `holdings_unavailable`: `materialize_order` on a catalog without holdings (the global
  one); use the steward's catalog.
- `stale_cursor`: the catalog changed; restart the listing without `cursor`.

`catalog_mismatch` is not an error code but a validation finding: the project's `catalog`
names another catalog. `validate` answers it as its one issue, `order` and
`materialize_order` as the one finding of `order_blocked`. Ask the server of the catalog
the project names; don't edit the project's `catalog`.

## Workflow

1. `search` for the name or words you have; Swedish terms usually match best. Registers,
   tables and variables named exactly that (case and diacritics aside) come first. One name is often in
   many registers, so narrow with `register` (found with `type: register`) and `type`. The
   order of the other hits is rough: read on before you say something is missing.
2. `show` the variable or register FQID from the hit.
3. `values` with the variable as `ref` for its codes by period, `segments` for its forms
   over time and `coverage` for its years.
4. To see what two tables join on, compare their columns with `schema`: `row_key: true`
   marks the ids of a row. `graph` holds history and lineage, not joins.

## Feedback

The global catalog has a `feedback` tool: a short note about the toolkit. A steward's
catalog has none.

- Offer it when a tool answer looks wrong, a variable or value code is missing, or a
  skill step did not work.
- Write the note, show the user the exact text and send it only after they say yes.
  Send nothing they have not seen.
- Never include register values, project contents, or names of people or projects. The
  server replaces runs of six or more digits and anything shaped like an email address with `<redacted>`, but that is a guard,
  not a licence.
- There is no reply. A user who wants one files an issue.

If a tool behaves differently from this page, trust its MCP schema, and send a note with
`feedback` or file an issue at
<https://github.com/adamaltmejd/regkit/issues>.
