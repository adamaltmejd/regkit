# Adding a data provider

A provider without a machine-readable metadata export enters the catalog through CSV
files. Its own staff can fill them in; finishing the job takes access to this project's
private inputs repository, one edit of a word list and a new pin of that repository.

## The files

Copy [`template/`](template/), a filled-in example, and replace its content. UTF-8 CSV
with a header row; a column the reader does not know is refused.

| File | One row per | Columns |
| --- | --- | --- |
| `registers.csv` | register | `register,name,description,from,to` |
| `tables.csv` (optional) | table of a register | `register,table,name,description,from,to` |
| `<register>.csv` | documented column | `table,column,label,definition,data_type,unit,codes,code_system,sensitive,identifier,from,to` |
| `codes/<name>.csv` | code | `code,label` |

- `register` is a short name: lowercase letters `a`–`z`, digits and single hyphens,
  starting with a letter and not ending in a hyphen (and not `class`). It names the
  register's file and becomes part of every public id, so choose it to last.
- `table` is a `table` of `tables.csv`, several separated by `;`, or blank for a register
  that is one table (leave `tables.csv` out).
- `column` is the name in the delivered file. `label` is a short name a researcher reads,
  and `definition` says what the value means. Describe a column whose meaning changed in
  one row per period, with `from` and `to`.
- `data_type` is `text`, `integer`, `decimal`, `date` or `datetime`.
- `codes` lists the values inline (`M=Man; F=Woman`) or names a file (`@benefit` is
  `codes/benefit.csv`). `code_system` only names a system you do not spell out.
- `sensitive` and `identifier` are `true`, `false` or blank (not stated). `sensitive` is
  `true` for data on health, criminal offences and the other special categories of GDPR
  articles 9 and 10. `identifier` is `true` for a value that identifies a person, a
  firm, a case or a record. Person and organisation numbers take fixed ids
  (`crates/DESIGN.md`, "The ledger").
- Dates are ISO days (`2020-12-31`), both bounds included; blank is unstated.

## What a register needs before release

| Needed | Where |
| --- | --- |
| An id for every variable | `ids.toml`, proposed by `reg-build mint` |
| Labels | `<register>.csv` |
| `sensitive` and `identifier` marks (`crates/DESIGN.md`, "Variable flags") | `<register>.csv` |
| Row keys: the columns that make a row unique in one delivered file (`crates/DESIGN.md`, "Row keys") | `curation.toml` |

The build refuses a variable without an id; the rest is judged at review. Sets, tags and
descriptions can wait.

## Taking a register into the catalog

1. Commit the files in the inputs repository under
   `catalog/source/transcriptions/<provider>/`.
2. In `curation/inputs.toml`, add a `[[provider]]` and an `[[input]]` with
   `reader = "transcription"`, that `path` and `provider`, and pin the new `commit`.
3. Add the provider's short name to `WORDS` in
   `crates/xtask/tests/provider_vocabulary.rs`.
4. Propose the ids, and add the lines you accept under `[variables]` of
   `curation/registers/<provider>/<register>/ids.toml`. Each id is permanent once
   published, so read them; `mint` changes nothing. It does not know a person or
   organisation number by name: change such a line yourself, in the template
   `personal-identity-number` to `personnr`.

       cargo run --release -p reg-build -- mint <provider>/<register> \
         --inputs <inputs checkout> --curation curation

5. State row keys and any correction in `curation.toml` beside it, for example:

       [[statement]]
       kind = "set"
       subject = "persons: var:personnr"
       fields = { row_key = true }
       evidence = "One row per person and year in each yearly file."

6. Lock and check the register alone:

       cargo run --release -p reg-build -- lock --alone <provider>/<register> \
         --inputs <inputs checkout> --curation curation
       cargo run --release -p reg-build -- build --alone <provider>/<register> --strict \
         --inputs <inputs checkout> --curation curation --out /tmp/<register>.db

7. Before the merge, run the full build (the `build-db` skill): only it makes the checks
   across registers.
