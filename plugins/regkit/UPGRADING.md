# Existing projects: what must change

For the agent working in a project made with an older regkit. A release can change what
the tools accept in a project's own files. No tool converts them: edit them as below.

## Before you start

- Update the local tools ([local-tools.md](skills/project-setup/references/local-tools.md))
  and the plugin. Both are the user's to run when installed with Homebrew or a plugin
  marketplace. On a runner server, a human also approves or rejects the runs awaiting
  review, then runs `reg-run update <server>` and `reg-run connect <server>`. A run still
  waiting after an update that changes the gate cannot be approved and is submitted again.
- Work in a clean Git tree and commit each entry on its own.
- Where `.regkit/mock/order_table.csv` exists, run `reg-mock fetch` once on the project as
  it is before you edit a binding (only a `schema_version` an entry raises comes first), and
  read `order_changes.txt` if it writes one (the `mock-data` skill, step 1). It compares
  with the last fetch, so it can no longer once the bindings have changed. It does not
  replace the entries below. A project from 0.125.0 or older has no such file and nothing
  to compare with: it fetches only in pass 2 below.
- Check the files, not memory of what the project was set up with. `regkit_version` in
  `project_data.json` names the release an order was written against, not which files the
  project has moved.

"After X" means a change newer than release X. An entry about the catalog's ids, columns,
types or code lists applies only once the `meta.catalog_version` of the catalog the project
uses is newer than X. A steward's catalog can run an older release, and there the ids still
have their old meaning: leave the entry until that catalog moves.

| The project has                                                         | Apply                                    |
| ----------------------------------------------------------------------- | ---------------------------------------- |
| local tools or the Codex plugin from 0.122.0 or older                   | After 0.122.0: repository renamed        |
| pinned files in `src/`: hash every one, `cell_key.R` too                | "Re-pin the gate files"                  |
| bindings under `scb/frida/` in `project_data.json`                      | After 0.122.0: FRIDA bindings            |
| bindings under `scb/ulf/` in `project_data.json`                        | After 0.122.0: ULF bindings              |
| `scb/fou/`, `scb/oljeleveranser-kommunvis/` or `riksarkivet/a1/`        | After 0.122.0: other bindings            |
| bindings under `scb/innovation-foretag/` in `project_data.json`         | After 0.123.0: CIS cooperation bindings  |
| dotted diagnosis codes in a `filter` or in `mock_rules.json`           | After 0.123.0: dotted diagnosis filters  |
| a column listed there, in `project_data.json` or `mock_rules.json`      | After 0.123.0: category columns are text |
| `schema_version` `10.1.0` or older in `project_data.json`               | After 0.124.0: project 11.0.0            |
| `"prefixes"` in a binding's `filter`                                    | After 0.124.0: mock codes under a prefix |
| `"quantiles"` in `mock_rules.json`                                      | After 0.124.0: quantiles stop at 0       |
| a column listed there, in `project_data.json` or `mock_rules.json`      | After 0.124.0: corrected code lists      |
| `char` columns delivered by a steward's MONA extract                    | After 0.124.0: `char` values             |
| no `integer64` handling in `src/inputs.R`                               | After 0.124.0: whole numbers             |
| a binding `filter`, on a steward's catalog                              | After 0.124.0: partial filter columns    |
| a `describe_data.R`, or a package one made                             | After 0.124.0: describe values           |
| `.regkit/mock/mock_spec.json`                                           | After 0.124.0: mock keys and ids         |
| bindings listed there, in `project_data.json`                           | After 0.124.0: check bindings            |
| `run.R` (MONA)                                                          | After 0.125.0: versions per result       |
| a step staging statistics or coefficients, an own gate policy or table file, or a `describe_data.R` | After 0.125.0: export gate 0.17.0 |
| a steward's order to run, its `delivery.period` or period-column rules  | After 0.125.0: last year on every file   |
| bindings under `scb/fou/` in `project_data.json`                        | After 0.125.0: FoU company form columns  |
| bindings listed there, in `project_data.json`                           | After 0.125.0: check bindings            |
| bindings under `scb/fob/` in `project_data.json`                        | After 0.125.0: FoB activity status 1960  |
| `scb/it-anvandning/tillgang-dator-hemma` over 2015                      | After 0.125.0: computer access 2015      |
| `.regkit/mock/mock_spec.json`                                           | After 0.125.0: mock spec version 4       |
| `scb/aktieagarstatistik/foretagets-bransch-naringsgren`                | After 0.125.0: shareholder industry codes |
| `.regkit/mock/answers/`                                                | After 0.125.0: mock codes from classifications |
| bindings listed there, in `project_data.json`                           | After 0.125.0: classification links that did not fit |
| a binding with `"type"` on a column listed there, or code reading it    | After 0.125.0: amounts typed as numbers  |
| bindings listed there, in `project_data.json`                           | After 0.125.0: SUN 2000 levels and SNI 2025 `00000` |
| a binding of an ATC column listed there                                 | After 0.125.0: veterinary ATC codes      |
| a binding of a ULF or Barn-ULF education level column listed there      | After 0.125.0: never attended school     |
| `.regkit/mock/answers/`                                                 | After 0.125.0: catalog API 12            |
| a binding of a column listed there                                      | After 0.125.0: more missing-value codes  |
| a binding of a SUN level column named there                             | After 0.125.0: SUN levels typed as text  |
| a binding `filter`                                                      | After 0.125.0: more filters are checked  |
| `scb/oljeleveranser-kommunvis/bolag` in `project_data.json`             | After 0.125.0: oil company names are identifiers |
| `schema_version` `11.0.0` or older in `project_data.json`               | After 0.126.0: project 11.1.0            |
| listed bindings, a binding `filter`, `weights` in `mock_rules.json`     | After 0.126.0: classification by variable |
| the plugin added without `--sparse`                                     | Smaller plugin install (optional)        |

Apply the entries that match in two passes. `reg-mock` refuses a project with an old
`schema_version` or with an id the catalog no longer has, so no command in pass 2 can run
between two entries, also where an entry says to run one:

1. **Edit**, entry by entry in the order below, except that steps 1 and 2 of
   "After 0.126.0: project 11.1.0" (the `schema_version`) come first. A source an entry splits
   in two needs its own entry in `mock_rules.json` (`rules_source_missing`).
2. **Run**, once for all of them: validate and order the project, `reg-mock fetch`,
   `compile` and `generate`, review the column rules in
   `mock_rules.json` where the compiled columns change, `reg-mock describe` where an entry
   asks for a new `describe_data.R`, and run the pipeline on the mock data. Give `describe`
   the old script's `--figures` or `--structure-only`: without either it reads every file for
   figures. The old script's `DESCRIBE_SPEC_JSON` marks `figures` per file and source.

A project can validate and still order other columns than it did. Read the
`period_clipped` notes from `validate` too, though they are only information: they often
name the variable that has the lost years.

No entry changes the project's cell keys or epoch. The gate's own notes are in
[export-gate.md][gate], under "What changed" and "Schema migrations".

The entries start from toolkit 0.122.0 (export gate 0.15.0, `project_data.json`
`10.1.0`). The earlier ones are in
[UPGRADING.md as it last had them](https://github.com/adamaltmejd/regkit/blob/07991cee6c4c654a8159fb5107255a895c6bab89/plugins/regkit/UPGRADING.md):
for a project older than 0.122.0, tell the user and follow those before the entries here.

[gate]: skills/research/references/export-gate.md

## After 0.122.0: the repository is `adamaltmejd/regkit`

The toolkit's GitHub repository was renamed from `registry-research-toolkit`. No project
file changes. These are the user's to run, before any other entry:

1. Releases built under the new name are attested under it, and `reg-run update` from
   0.122.0 or older refuses them. Update the laptop before the next `reg-run update`:
   `brew upgrade regkit`, or without Homebrew update the plugin and then run its
   `scripts/install.sh`.
2. Codex only: the marketplace is now named `regkit`. Remove the plugin and the old
   marketplace, then add both again:

   ```sh
   codex plugin remove regkit@registry-research-toolkit
   codex plugin marketplace remove registry-research-toolkit
   codex plugin marketplace add adamaltmejd/regkit --sparse .agents/plugins --sparse plugins/regkit
   codex plugin add regkit@regkit
   ```

## Re-pin the gate files

Every project with pinned files compares all of them with [export-gate.md][gate]'s table,
whatever release it comes from: `sha256sum` (macOS: `shasum -a 256`) on `src/cell_key.R`,
the schema, the policy and, on MONA, `export_gate.R`. `PINS` in `run.R` and `[gate]` in
`runner.toml` say what the project pinned, not what the plugin has now, and `[gate]` does
not name `cell_key.R`. If all match, nothing here applies.

**An old `cell_key.R`: tell the researcher before replacing it**, and they decide when. From
0.7.0 (`CELL_KEY_VERSION` in the file), the new copy gives every cell of up to 2^27 rows
(about 134 million) the same key, and so the same noise, as before; the next run, mock or
real, computes again every step that counts with cell keys. Only a larger cell can get
other noise than an export already holds: its table may then not match the earlier result,
and the two versions together reveal more than one, so record the overlap for review
(`research` skill, "Results"). Until the file is replaced, a newly generated
`describe_data.R` stops on it. On MONA, a researcher who wants to wait puts off the whole
re-pin, since the new `run.R` pins the new file. A copy below 0.7.0 is older than these
entries: follow the earlier ones first ("Before you start").

First read the "What changed" entries for the other files to replace (`cell_key.R` and
so on). A copy replaces the whole file: first move any function of the project's own in it
to another file in `src/`, and list that file in `SRC_FILES` in `src/pipeline.R`, which
sources only the files listed there.

**Runner server (`runner.toml`).** From the project folder, with `reg-export-gate` at the
latest release:

1. `reg-export-gate stock --out src` writes the gate's `aggregates.schema.json` and
   `aggregates-min10.policy.json` over the copies in `src/`. A policy the project wrote
   under another name is not touched. It does not write `cell_key.R`: copy
   that from the `project-setup` skill's `pinned/` into `src/`.
2. `sha256sum src/aggregates.schema.json src/aggregates-min10.policy.json` (macOS:
   `shasum -a 256`).
3. In `runner.toml`, set `version` (the file's own `"version"`) and `sha256` in both
   `[gate]` lines. A shipped file's must equal the table in [export-gate.md][gate]; if the
   files are newer than the table, update the plugin first: it says what the code must
   change. A `policy` line naming the project's own policy stays until an entry below
   edits that file.
4. `reg-run local pipeline`.
5. Before `reg-run submit`, the human runs `reg-run update <server>`, so the server pins
   the same gate. A run that was awaiting review under the old gate can't be approved:
   submit it again.

**MONA (`run.R`).** `stock` does not write `export_gate.R`, which MONA runs. Take every
pinned file from the plugin instead:

1. Copy `export_gate.R`, `aggregates.schema.json`, `aggregates-min10.policy.json` and
   `cell_key.R` from the `project-setup` skill's `pinned/` into `src/`.
2. Note `DATA_DIR`, `PACKAGES` and any `MEMORY_GIB` or `TEMP_DIR` in the project's
   `run.R`, copy the skill's `template/run.R` over it and put them back. Its `PINS` match
   the copied files. A project with its own policy also keeps its `POLICY` line and that
   file's `PINS` entry.
3. `Rscript run.R` (a mock run).
4. Tell the researcher to upload `run.R` and every file in `src/`.

**Both.** In the project's `AGENTS.md`, set the versions under "Pins" to those of the files
now pinned ([export-gate.md][gate]'s table).

## After 0.122.0: check FRIDA bindings against their columns

More FRIDA columns follow what they hold. For every source using `scb/frida`, compare
its bindings with the catalog's columns, tables and years.

The following `binding.variable` suffixes under `scb/frida/` have been removed:

| Removed id | Column | Replacement id | Years |
| --- | --- | --- | --- |
| `v712-11` | `V712_115` | `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-119` | 2007–2011 |
| `v712-11` | `V712_115` | `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-115` | 2013 |
| `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-116-2` | `V712_116` | `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-115` | 2007–2012 |
| `avdrag-bransle-metallurg-ovriga` | `V712_118` | `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-118` | 2013 |
| `avdrag-bransle-metallurg-ovriga` | `V712_119` | `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-118` | 2007–2012 |
| `naringsgren` | `BSNI2007` (`korstrackor`) | `naringsgren-huvudsaklig-bsni2007` | 2008, 2012–2015 |
| `naringsgren` | `BKUNGR` (`individtabeller`) | `bkungr` | 2000–2006 |
| `va17-2` | `VA17` | `va17` | 2024 |
| `in-och-upplaning-fran-allmanheten` | `VA18` | `upplaning-fran-allmanheten-block-a` | 2022–2024 |

These retained ids lost the columns below.

| Retained id (under `scb/frida/`) | Column moved | Destination id | Years |
| --- | --- | --- | --- |
| `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-115` | `V712_115` | `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-119` | 2012 |
| `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-118` | `V712_118` | `avdr-for-skatt-pa-bransle-metallurgiska-processer-v712-118-2007` | 2007–2012 |
| `maskintimmar-summa` | `MTIMTRAKT` | `maskintimmar-summa-jord-och-skogsbruk` | 2007 |
| `antal-anstallda` | `VG70` | `vg70` | 2022–2024 |
| `skulder-till-kreditinstitut` | `VA17` | `va17` | 2022–2023 |
| `livranta` | `PKULI428` | `livranta-helt-skattepliktig` | 2016 |
| `zsaink` | `ZSAINK` | `antagandeinkomst-sjuk-aktivitetsersattning` | 2016 |
| `underskott-av-aktiv-naringsverksamhet-nundat1` | `NUNDER` | `underskott-naringsverksamhet` | 2014 |
| `numrering` | `V7014` | `lopnummer-deklarationsblanketter` | 2017–2024 |

## After 0.122.0: check ULF bindings against their columns

More ULF variables held two different things. For every source using `scb/ulf`, compare
its bindings with the catalog's columns and years.

The following `binding.variable` suffixes under `scb/ulf/` have been removed:

| Removed id | Column | Replacement id | Years |
| --- | --- | --- | --- |
| `sy0422` | `SY0422` | `forvarvsarbete-onskad-omfattning-sy0422` | all |
| `sy0423` | `SY0423` | `forvarvsarbete-heltid-sy0423` | all |
| `yrke-nuvarande-arbete-isco-4-siffrig-iscoup-2` | `ISCOup_2` | `iscoup-2` | 2012–2015, 2018–2019 |

These retained ids lost the columns below. Several of them took another column in
exchange, so check the years each one now covers.

| Retained id (under `scb/ulf/`) | Column moved | Destination id | Years |
| --- | --- | --- | --- |
| `ha1089` | `HA1089` | `stiga-upp` | 2002–2005, 2007 |
| `veckor-fritidsbostad` | `FT0080` | `veckor-fritidsbostad-ft0080` | 1980–1981 |
| `ft0081` | `FT0081` | `veckor-fritidsbostad` | 2002–2005, 2007 |
| `ej-sova-ostort` | `BO0321` | `ej-sova-ostort-1998` | 2006–2007 |
| `kiropraktor-mm` | `HA0470` | `kiropraktor-homeopat` | 1975, 1977, 1980–1981 |
| `legat-pa-sjukhus` | `HA0450` | `legat-pa-sjukhus-eller-sjukhem-ha0450` | 1975, 1977, 1980–1981 |

The codes of `BO0321` differ after the move. 0.122.0 listed `1` Ja, ofta, `2` Ja, ibland, `3` Nej aldrig,
`8` and `9` for 2006–2007; the replacement id lists `1` Ja, `2` Nej, `8` and `9`. Check filters, recodes and
mock rules on the column.

## After 0.122.0: check bindings in three other registers

For every source using one of these registers, compare its bindings with the catalog's
columns and years.

| Register | Old `binding.variable` suffix | Column and table | New suffix | Years |
| --- | --- | --- | --- | --- |
| `scb/fou` | `orgnr-12` | `SCBID`, `svenska-internationella-koncerner` | `orgnr-12-moderbolag` | 2017, 2019, 2021, 2023 |
| `scb/oljeleveranser-kommunvis` | `kalenderar` (removed) | `ar` | `ar` | 2024–2025 |
| `scb/oljeleveranser-kommunvis` | `namn-pa-foretaget` (removed) | `bolag` | `bolag` | 2024–2025 |
| `scb/oljeleveranser-kommunvis` | `kommun` (removed) | `Kommun` | `kommunnamn` | 2012, 2015–2023 |
| `scb/oljeleveranser-kommunvis` | `kommun-lk` (removed) | `lk` | `kommunkod` | 2012, 2015–2022 |
| `riksarkivet/a1` | `atb-alpost` | `ATB`, `alpost` | `antagningsomgang-atb` | HT1977–VT1982 |
| `riksarkivet/a1` | `motsv-arpost` | `MOTSV`, `arpost` | `markerad-motsvarande-utbildning` | HT1977–VT1982 |
| `riksarkivet/a1` | `ar-023` | `AR_023`, `arpost` | `ar-023-svar-ar-522` | HT1986–VT1987 |
| `riksarkivet/a1` | `aleh` | `ALEH`, `arpost` | `ytterligare-handl-ale` | HT1977 |

The catalog now spells the oil column `kommun` for all years, while the 2012–2017 deliveries use `Kommun`.

## After 0.123.0: CIS cooperation bindings

The cooperation columns (`CO11` to `CO85`) under `scb/innovation-foretag` are now one variable per
partner type and place. For every source using the register, compare its bindings with the catalog's
columns and years.

These `binding.variable` suffixes were removed. In a suffix, `<place>` is by the column's last digit:
`1` `sverige`, `2` `ovriga-europa`, `3` `usa`, `4` `kina-indien`, `5` `ovriga-lander`. The old
`cis2002-*` suffixes ended `sverige` for `1` and `platskolumn-<digit>` for the others.

| Removed id (under `scb/innovation-foretag/`)          | Columns      | Replacement id                                |
| ---------------------------------------------------- | ------------ | --------------------------------------------- |
| `cis2002-samarbete-koncernforetag-…`                  | `CO1x`       | `samarbete-koncernforetag-<place>`             |
| `cis2002-samarbete-leverantorer-…`                    | `CO2x`       | `samarbete-leverantorer-<place>`               |
| `cis2002-samarbete-konkurrenter-…`                    | `CO4x`       | `samarbete-konkurrenter-<place>`               |
| `cis2002-samarbete-konsulter-…`                       | `CO5x`       | `samarbete-konsulter-<place>`                  |
| `cis2002-samarbete-universitet-…`                     | `CO6x`       | `samarbete-universitet-<place>`                |
| `cis2002-samarbete-offentlig-forskning-…`             | `CO7x`       | `samarbete-privata-fou-institut-<place>`       |
| `typ-av-samarbetspartner-geografiskt-fordelat-co31x`  | `CO31x`      | `samarbete-privata-kunder-<place>`             |
| `typ-av-samarbetspartner-geografiskt-fordelat-co32x`  | `CO32x`      | `samarbete-offentliga-kunder-<place>`          |
| `typ-av-samarbetspartner-geografiskt-fordelat-co8x`   | `CO8x`       | `samarbete-offentliga-forskningsinstitut-<place>` |

The old name of the `CO7x` ids was wrong: in 2014–2016 the column is private R&D institutes, and public
research institutes are `CO8x`. Check any analysis that relied on the name.

The catalog now also has cooperation columns for 2002–2014 (for 2008–2010 not `CO5x`). Do not
pool a column across waves by its name: `CO7x` is public research institutes through 2008–2010 and private
R&D institutes from 2010–2012, and other ids cover a wider group or place in early waves (the variable's
description says which). The `CONA` ids and the 2000–2002 ids did not change.

## After 0.123.0: dotted diagnosis filters

**An order with a dotted diagnosis filter may have delivered no rows: check it.** A
delivery may write ICD-10 codes without the dot (`I219` for `I21.9`), and a filter
matches the text exactly. Tell the user to look at the row counts of any extract already
delivered with such a filter.

The catalog states `code_spelling: "undotted"` (`segments`, `show`) on
`sos/par/huvuddiagnoskod` and `sos/dors/underliggande-dodsorsak`, and a steward's catalog
may state it on more variables. On those:

1. In `project_data.json`, write each `filter` code and prefix without its dot (`I219`,
   not `I21.9`; `I21`, not `I21.`). `validate` refuses a dotted one
   (`filter_code_spelling`). Validate and order again.
2. In `mock_rules.json`, do the same for the column's `codes`, `weights` keys and
   `codes_from` file, and for a key pool attribute's codes that the column draws. Update
   `reg-mock`, then run `reg-mock fetch`, `compile` and `generate` again: mock data now
   writes these columns' codes without dots. `reg-mock` 0.123.0 and older keeps the dots
   of codes it takes from a value set or `mock_rules.json`, so a filter whose codes and
   prefixes all have four or more characters, written without the dot, leaves an empty
   mock file, with exit 0 and no message.
3. In analysis code, compare with codes written without the dot.

Elsewhere, list both spellings in a filter where `validate` warns
`filter_spelling_unstated`.

## After 0.123.0: category columns are text

The catalog typed some columns `integer` or `decimal` although their codes are not numbers, so
`reg-mock` refused them (`code_invalid`). If a source binds one of the columns below, run
`reg-mock fetch`, `reg-mock compile` and `reg-mock generate` again and apply what its group says.
Some of these changes cover only some years; the catalog's segments say which.

Now `text`. Remove a numeric `"type"` from the binding, and change pipeline code that reads the
column as a number:

- `scb/aku/alssyk2`, `scb/aku/bissyk2-aku-aldre` (1996)
- `scb/fordonsreg/karosserikod` (1997–1998)
- `scb/frida/objektsform`, `scb/frida/sru-blankett-schema`
- `scb/kust-strander-oar/storasjostrand` (2019)
- `scb/livsmedelsforsaljning/registerstatus` (2012–2014)
- `scb/ombyggnad-och-rivning/hustyp` (the demolition table)
- `scb/personalutbildningsstatistik/h-region`
- `scb/tjansteforetagens-forbrukning/registerstatus`,
  `scb/tjansteforetagens-forbrukning/uppgiftstatus` (2010–2011)
- `scb/ulf/sy4364`, `scb/ulf/yrkeskod-enligt-fob80-foretagare`,
  `scb/ulf/yrkeskod-fob80-nyk-arbetslosa-pof`, `scb/ulf/yrkeskod-for-ovriga`
- `sos/thr/transtyp` (2013 on)

Shorter code list, and `integer` where it was `decimal`. Remove the dropped codes from a `filter`
on the binding and from `codes`, `map` and `weights` in `mock_rules.json`:

| Column                                            | Dropped codes                        |
| ------------------------------------------------- | ------------------------------------ |
| `scb/frida/finns-i-rtb-31-12-undersokningsaret`   | `J`, `N`                             |
| `scb/hut/ubkoen`, `scb/linda/kon`                  | `K`, `M`                             |
| `scb/larare-utanfor-yrket/kon` (2022)             | `K`, `M`                             |
| `scb/utbildningsanalyser/kon` (2014, 2016)        | `K`, `M`                             |
| `scb/stuv/fodelseland-varldsdel` (2021)           | the country names (`AFGHANISTAN`, …) |
| `scb/bylbbs/hustyp-5092` (2009)                   | `F`, `S`; `11`–`40` replace them     |

No code list any more (`coded` is `no`): the value set only says what some values stand for. Remove
a `filter` on the binding and `weights` in `mock_rules.json`; the mock draws the column from its
type:

- `scb/kommunalekonomisk-utjamning/` `ba`, `bf`, `ee`, `ek`, `es`, `ft`, `ha`, `ht`, `hu`, `hv`,
  `im`, `in`, `na`, `nb`, `rl`, `sa`, `te`, `vf`, `vo`
- `scb/ksju/fallk`, `scb/ksju/fallm`, `scb/ksju/falltot`
- `scb/fou/utgifter-fou-kommande-ar`
- `scb/frida/alder-31-12` (2000–2006), `scb/gyst/alder` (2011–2012)

Nothing to edit where a code became a missing-value code, which the mock now draws as an empty
cell: `scb/arbetsorsakade-besvar/kontaktl`, `scb/gyst/insamlingsmetod`,
`scb/intradet-pa-arbetsmarknaden/utlandsk-bakgrund`.

## After 0.124.0: project 11.0.0

The version check and `schema_version` are steps 1 and 2 of "After 0.126.0: project 11.1.0",
which every such project also gets.

1. Delete every `follow_successor` and `display_name`, on catalog columns and on columns
   entered by hand. The site wrote `follow_successor: false` on every column it added, so
   nearly every project made there has it. The project's hash changes.
2. Where `follow_successor` was `true`, the order no longer runs on into the variable's
   successor. `validate` warns `variable_replaced` and names it: order the successor as
   its own column, in a source on the successor's table. **Report the added column to the
   researcher**: it changes the order.
3. A `{from, to}` period that runs backward and a `window` year outside 1900–2099 are now
   refused: put `from` first, and correct a mistyped year.
4. Run `reg-mock fetch` again, then `reg-mock compile` and `reg-mock generate`, as in the
   [mock-data](skills/mock-data/SKILL.md) skill. Commit the answers and `mock_spec.json`.
   A school-year table's mock files (the order lists it in `school_year_tables`) now run
   from 1 July: `_2019` is 2019/20, so their names and content change.
   In `delivery`, the year of such a file is the school year's first: key the 2019/20 file
   `2019` in `files` (a year with no key falls back to `file`, or the standard name, without a
   warning) and check what `{year}` in `file` now names. A period in calendar years can now
   reach one school year more. Generate `describe_data.R` again.

## After 0.124.0: mock codes under a prefix

A mock column under a `filter` prefix, with no codes of its own, now draws the linked
classification's codes under the prefix (`F320`, `F321`) instead of the prefix itself
(`F32`). Run `reg-mock fetch`, `compile` and `generate` again. `weights` in
`mock_rules.json` that name a prefix are refused (`weights_code_unknown`), and a refused
`compile` writes no spec: take the column's `weights` out, run `compile`, read the codes
now drawn in `mock_spec.json`, and put `weights` back naming those (or state `codes`
beside the old weights). Analysis code that matched the
prefix exactly (`code == "F32"`) now matches nothing on the mock, as on real data: match
the start of the code.

## After 0.124.0: quantiles stop at 0

A numeric column whose `quantiles` are all 0 or more no longer draws negative values. Run
`reg-mock compile` and `generate` again. For a variable that does go below 0, add `"min"`
to its column rule, no greater than `p10`.

## After 0.124.0: corrected code lists

The catalog listed some codes no column holds: totals, ranges, junk and duplicate items, and a
second coding the column's type cannot store. If a source binds a column below, run
`reg-mock fetch`, `reg-mock compile` and `reg-mock generate` again, and remove the dropped codes
from a `filter` on the binding and from `codes`, `map` and `weights` in `mock_rules.json`. Some
of these changes cover only some years; the catalog's segments say which.

| Column                                                                 | Dropped codes                 |
| ---------------------------------------------------------------------- | ----------------------------- |
| `scb/aes/antal-datoraktiviteter`, `scb/aes/antal-internetaktiviteter`  | `1-6`                         |
| `scb/aes/feduseb`, `nfeuseb` and `kunskapsanvandning-*`                | `4 Ingen alls`                |
| `scb/arbetsmiljoundersokningen/annatyrk`                               | `9 Bortfall`; `9` replaces it |
| `scb/arbetsorsakade-besvar/` `anmano*` and `ej-anmalt-*`               | `0 Nej ej skäl`               |
| `scb/ep-val-deltagande/rostratt`                                       | `1+2+3`                       |
| `scb/fasit/lokala-arbetsmarknader-bla03reg`                            | `LA0301`–`LA0406`             |
| `scb/fastighetspriser/typ-av-smahusbebyggelse` (1999–2005)             | `F`, `K`, `O`, `R`            |
| `scb/fastighetspriser/typ-av-smahusbebyggelse-typbebyggnsma` (2008–2012) | `F`, `K`, `O`, `R`          |
| `scb/hut/pkoen` and `pkoen3`–`pkoen8`                                  | `K`, `M`                      |
| `scb/isen/statuskod-scb-granskning`                                    | `11-13`                       |
| `scb/lbr/kod-for-undergroda` (2025)                                    | `172,`                        |
| `scb/livsmedelsforsaljning/emv` (2014)                                 | `15830:A _`                   |

A column whose remaining codes are all whole numbers is now `integer`, where it was `decimal`
or, for `rostratt` (2019, 2024), `text`. The mock writes it as an integer (`int32` in Parquet,
`long` in Stata) with the same codes: change pipeline code that expects a double, or that reads
`rostratt` as text. The delivered file may still store such a column as a double (`float`), so
analysis code must take either; where the delivered storage is known, record it (`project-data`
skill, [delivered-data.md](skills/project-data/references/delivered-data.md)). Remove a
`"type": "decimal"` on its binding (`binding_type_differs`) unless it records how the
delivered file stores the column, and a `filter` or `stored.type` that `compile` refuses
(`filter_storage`).

## After 0.124.0: `char` values arrive without padding

For a project with data delivered by a steward's MONA extract. The runner no longer pads
a `char` or `nchar` value with blanks to the column's length: `0180` arrives as `0180`,
not `0180 `, as the mock already had it, and a value of blanks only is `""`. This holds
for files extracted by the newer runner, so ask the data manager if unsure.

1. Change pipeline code written for padded values (`code == "0180 "`, a fixed width):
   match the code itself.
2. In `mock_rules.json`, remove trailing blanks from the codes of `char` and `nchar`
   columns, such as codes calibrated from a describe package of a padded delivery, then run
   `reg-mock compile` and `generate`.
3. Before stacking or merging files from an earlier delivery with newer ones, strip the
   trailing blanks of the earlier ones' `char` and `nchar` columns only (the order file
   names each column's `storage.type`): `sub(" +$", "", x)`. Keep leading blanks, and leave
   other columns as they are: `trimws()` can make two different keys one.
4. If the cell key is drawn from a `char` id that is not a löpnummer and had padding, its
   keys change with the next delivery. Tell the human before results from it are exported
   over cells that were exported before.

## After 0.124.0: whole numbers beyond 32 bits

`read_source()` in a project's `src/inputs.R` stacked a year arrow reads as `integer`
with one it reads as `integer64` into meaningless tiny decimals, without a warning, when
only one year's values were beyond 32 bits (a large income or id in a `bigint` column).
The mock run does not show it. In `read_source()`, after `d <- setNames(...)`, add the
loop over `integer64` columns from
[the template's `inputs.R`](skills/project-setup/template/src/inputs.R), which makes each
a double and stops at 2^53. Do the same where other code of the project reads delivered
Parquet with arrow and stacks the years. Then run the pipeline again: results from real
data read the old way can be wrong.

## After 0.124.0: partial filter columns

A code filter is now refused (`filter_column_missing`) where a file's column holds the
filtered variable over only some of the years it delivers: it dropped every row of the
other years, in all columns. Run `order` again. Where it blocks, either narrow the
source's `period` to the years the message leaves, or remove the `filter` and select the
rows in the analysis. A file extracted before this has no rows for those years.

## After 0.124.0: describe values

A `describe_data.R` from 0.124.0 or older can get delivered data wrong in three ways. Run
`reg-mock describe` again, and run the new script where a package is still to be used:

- Person ids written both with and without leading zeros or a trailing `.0` (`00000001`,
  `1.0` and `1`) counted one person twice, so a group under the floor could be published.
  If a delivery may spell its ids in two ways, do not use or pass on the figures of the
  earlier package, and tell the user. The new script withholds such a source
  (`unit_key_spellings`).
- Text that reads as no number, a decimal comma the script had not detected among it,
  counted as `missing` in `describe_present`, so `null_rate` in `mock_rules.json` can be
  too high and quantiles too low. It is now counted as `unread`.
- `delivery.layout`'s `separator`, `decimal` and `encoding` did not reach the script. It
  now holds a text file to each: a separator or encoding that does not fit the delivered
  file leaves it `undetermined`, and under a decimal comma a number with a dot is `unread`.
  Check them against the files; take out what nobody has confirmed.

## After 0.124.0: mock keys and ids

`reg-mock compile` and `generate` handle keys and ids differently. Compile again, commit
`mock_spec.json`, and generate the mock data again. What changes:

- No part of a row key is missing unless its rule states `null_rate`: the spec gains
  `"null_rate": 0.0` on such columns.
- A `null_rate` stated on an identifier, key or pool column now applies. It was ignored:
  check that each one in `mock_rules.json` is meant.
- Random ids do not repeat within a file while the column holds enough, and a column too
  narrow for nine digits gets shorter ids: before, the run stopped or wrote ids wider
  than the column. The ids of a column that drew a repeated or too wide one change.
- A `unit_key` that the catalog renames between years now marks the id in every year, so
  the years join. Where this applies, also make `describe_data.R` again before its next
  run: those years got no figures.

`compile` now warns `row_key_repeats` where the mock can still repeat a row key. Let
`src/` assert that key on real data only, and remove any dedup added to get a mock run
through: on real data it would hide real duplicates.

## After 0.124.0: check bindings against their columns

More variables held two different things, or one thing under two ids. For every source using a
register in the tables below, compare its bindings with the catalog's columns and years.

These `binding.variable` suffixes were removed. Replace one with the new suffix for the column
and years the source orders.

| Register | Removed suffix | Column | New suffix | Years |
| --- | --- | --- | --- | --- |
| `scb/aku` | `anknytningsgrad-aku` | `Grad` | `anknytningsgrad` | 2013–2015 |
| `scb/aku` | `grad` | `GRAD` | `anknytningsgrad` | 2005–2012 |
| `scb/arbetsmiljoundersokningen` | `annatarb05-3851` | `AnnatArb05` | `annatarb05` | 2005 |
| `scb/arbetsmiljoundersokningen` | `besvar-byte-av-yrke` | `BESVABYT` | `besvar-orsak-yrkesbyte` | 1997 |
| `scb/arbetsmiljoundersokningen` | `besvar-i-tidigare-yrke` | `BESVARAV` | `arbetsbesvar-tidigare-yrke` | 1997 |
| `scb/arbetsmiljoundersokningen` | `fortfarande-besvar-tidigare-yrke` | `FORTFARA` | `fortfarande-dessa-besvar` | 1997 |
| `scb/arbetsmiljoundersokningen` | `kvallsarbete-halvdag-hs` | `kvallant` | `kvallsarbete-minst-halvdag` | 2021 |
| `scb/arbetsmiljoundersokningen` | `lan-enligt-folkbokforingen` | `Lan` | `lan` | 2024 |
| `scb/arbetsmiljoundersokningen` | `nattarbete-halvdag-hs` | `nattant` | `nattarbete-minst-halften` | 2021 |
| `scb/arbetsmiljoundersokningen` | `vridenmy` | `VRIDENMY` | `vriden-arbetsstallning` | 1997, 1999, 2001 |
| `scb/arlig-energistatistik` | `kontrollnr` | `knr` | `foretagets-id-nummer` | 2023–2025 |
| `scb/arlig-energistatistik` | `sammanlagd-generatoreffekt-max-netto-knr` | `KNr` | `foretagets-id-nummer` | 2022 |
| `scb/branslestatistik` | `bransleslag-maxi` | `Maxi` | `bransleslag-maxi-kvbr` | 2006 |
| `scb/branslestatistik` | `bransleslag-mini` | `Mini` | `bransleslag-mini-kvbr` | 2006 |
| `scb/branslestatistik` | `ovriga-branslen` | `BBen` | `ovriga-branslen-i-klartext` | 2006 |
| `scb/branslestatistik` | `text1-2581` | `Text1` | `text1` | 2026 |
| `scb/esk` | `namn` | `namn` | `firmanamn-scbidnamn` | 2026 |
| `scb/fasit` | `bbrnvx` | `BBRNVX` | `vaxelvist-boende-barn` | 2024 |
| `scb/fasit` | `ietabe` | `IETABE` | `etableringstillagg` | 2024 |
| `scb/frida` | `aavkastf` | `AAVKASTF` | `underlag-avkastningsskatt-15-pens` | 2024 |
| `scb/frida` | `aavkastf2` | `AAVKASTF2` | `underlag-avkastningsskatt-30-forsak` | 2024 |
| `scb/frida` | `avdr-for-skatt-pa-kraft-som-forbr-eller-salts-for-v701-13` | `V701_13` | `elkraftavdrag-kemisk-reduktion-volymer` | 2014–2023 |
| `scb/frida` | `avdr-for-skatt-pa-kraft-som-forbr-framstallning-av-v701-17` | `V701_17` | `elkraftavdrag-framstallning-volymer` | 2014–2023 |
| `scb/frida` | `avdr-for-skatt-pa-kraft-som-forbr-overforing-av-v701-19` | `V701_19` | `elkraftavdrag-overforing-elnatet-volymer` | 2014–2023 |
| `scb/frida` | `avdr-for-skatt-pa-kraft-som-forbr-v701-15` | `V701_15` | `elkraftavdrag-energieffektivisering-vol` | 2014–2017 |
| `scb/frida` | `avdr-for-skatt-pa-ratallolja-export-v736-11` | `V736_11` | `avdrag-ratallolja-export-volym` | 2014–2022 |
| `scb/frida` | `avsattning-periodiseringsfond-2-ar` | `NSKPERU` | `avsattning-till-periodiseringsfond` | 2016 |
| `scb/frida` | `fastighetsskatt-hyreshus-04-ht` | `AFSKHT` | `underlag-fastighetsskatt-tomt-hyreshus` | 2024 |
| `scb/frida` | `handelbolagets-rakenskapsar-fr-o-m` | `V7015` | `rakenskapsarets-borjan` | 2024 |
| `scb/frida` | `handelbolagets-rakenskapsar-t-o-m` | `V7016` | `rakenskapsarets-slut-v7016` | 2024 |
| `scb/frida` | `ovriga-forandringar-2` | `VG51` | `ovriga-forandringar` | 2017–2020, 2022–2024 |
| `scb/frida` | `v4505` | `V4505` | `utdelning-beskattats-tjanst-forenkl` | 2024 |
| `scb/frida` | `v7500` | `V7500` | `varor-och-legoarbeten` | 2024 |
| `scb/frida` | `v7706` | `V7706` | `skogsavdrag-substansminskningsavdrag` | 2024 |
| `scb/frida` | `v7761` | `V7761` | `skogsavdrag-substansminskningsavdrag` | 2024 |
| `scb/gymnasieskola-betyg` | `inriktninggr` | `InriktningGr` | `inriktning-fristaende-grundskola-inriktning` | 2024–2025 |
| `scb/hek` | `allmanna-avdrag-samt-forlustavdrag-aallmfl` | `AALLMFL` | `aallmfl` | 1995 |
| `scb/hek` | `antal-objekt-i-ram` | `BSTORAN` | `stora-n-per-stratum` | 1995, 2001–2002 |
| `scb/hek` | `bostadsratt-typ-av-overlatelse` | `BBSTYP` | `typ-overlatelse-arv-gava` | 1995 |
| `scb/hek` | `bvikt-2` | `BVIKT` | `hushallsvikt-okalibrerad` | 1995 |
| `scb/hek` | `marginalskatt-total` | `SMSKTOT` | `marginalskatt-procent-total` | 1975 |
| `scb/hek` | `marginalskatt` | `SMSKS` | `marginalskatt-i-procent` | 1975 |
| `scb/intradet-pa-arbetsmarknaden` | `sysselsattningsstatus-november-2` | `SyssStat_Far` | `sysselsattningsstatus-november-far` | 2006 |
| `scb/intradet-pa-arbetsmarknaden` | `sysselsattningsstatus-november-3` | `SyssStat_Mor` | `sysselsattningsstatus-november-mor` | 2006 |
| `scb/iot` | `ags-sarskild-loneskatt-individ` | `PAGSFT` | `pagsft` | 2025 |
| `scb/iot` | `clonf` | `CLONF` | `summa-lon-och-formaner-enligt-kontrolluppgifter-ckulonf-2` | 2025 |
| `scb/iot` | `nedsattning-avkastningsskatt-pga-avtal` | `BAAVK` | `nedsattning-avkastningsskatt-avtal` | 2010–2015 |
| `scb/iot` | `papens` | `PAPENS` | `summa-pension-enligt-kontrolluppgift-kupenst-2` | 2025 |
| `scb/iot` | `pssp` | `PSSP` | `summa-allman-pension-tjanstepension-tjanst-kuapens-2` | 2025 |
| `scb/iot` | `tlonf` | `TLONF` | `summa-vissa-skattepliktiga-formaner-kulonf-2` | 2025 |
| `scb/iot` | `underlag-efterlevandepensionsavgift` | `AEPAVGX` | `underlag-efterlevande-pension-forar` | 2009 |
| `scb/it-anvandning` | `ai-hinder-brist-expertis` | `E_AI_BLE` | `ai-ej-brist-expertis` | 2021 |
| `scb/it-anvandning` | `ai-hinder-dataskydd` | `E_AI_BCDP` | `ai-ej-dataskydd` | 2021 |
| `scb/it-anvandning` | `ai-hinder-datatillgang` | `E_AI_BDDT` | `ai-ej-datatillgang` | 2021 |
| `scb/it-anvandning` | `ai-hinder-ej-anvandbar` | `E_AI_BNU` | `ai-ej-anvandbar` | 2021 |
| `scb/it-anvandning` | `ai-hinder-etik` | `E_AI_BEC` | `ai-ej-etik` | 2021 |
| `scb/it-anvandning` | `ai-hinder-hog-kostnad` | `E_AI_BCST` | `ai-ej-hog-kostnad` | 2021 |
| `scb/it-anvandning` | `ai-hinder-inkompabilitet` | `E_AI_BINC` | `ai-ej-inkompabilitet` | 2021 |
| `scb/it-anvandning` | `ai-hinder-rattslig-klarhet` | `E_AI_BLEG` | `ai-ej-rattslig-klarhet` | 2021 |
| `scb/it-anvandning` | `edi-bestallningar-fran-ovriga-eu` | `AXSEU` | `tog-emot-edi-bestallningar-eu` | 2026 |
| `scb/it-anvandning` | `edi-bestallningar-fran-resten-varlden` | `AXSWW` | `tog-emot-edi-bestallningar-varlden` | 2026 |
| `scb/it-anvandning` | `edi-bestallningar-fran-sverige` | `AXSHM` | `tog-emot-edi-bestallningar-sverige` | 2026 |
| `scb/it-anvandning` | `foretaget-anvander-erp-system` | `ITERP1` | `anvander-erp-affarssystem` | 2026 |
| `scb/it-anvandning` | `spelat-eller-laddat-ner-spel` | `B3m` | `spela-ladda-ner-spel` | 2026 |
| `scb/ivp` | `antanst` | `AntAnst` | `antal-anstallda` | 2025 |
| `scb/ivp` | `metlev` | `MetLev` | `imputeringsmetod-lev` | 2002–2015 |
| `scb/ivp` | `metlev2` | `MetLev2` | `imputeringsmetod-lev-enhet2` | 2002–2015 |
| `scb/ivp` | `mettot` | `MetTot` | `imputeringsmetod-tot` | 2002–2015 |
| `scb/ivp` | `mettot2` | `MetTot2` | `imputeringsmetod-tot-enhet2` | 2002–2015 |
| `scb/kkv` | `fodelseland-varldsdel-flergen` | `FodelseLand_Varldsdel_Flergen` | `fodelseland-varldsdel` | 2025 |
| `scb/kommunalekonomisk-utjamning` | `utjamning-kommuner-utfall-kr-inv` | `Utfall` | `utjamning-utfall-kr-per-inv` | 2023 |
| `scb/lararreg` | `nivakodtjl` | `NivaKodTjl` | `tjanstgoringsniva-tjanstlediga` | 2025–2026 |
| `scb/lararreg` | `tjanstledig-prtjledig` | `PrTjLedig` | `tjanstledig-hosttermin` | 2025–2026 |
| `scb/linda` | `fastighetsskattereduktion-hushall` | `SREDBOH` | `underlag-skattereduktion-fastighetsskatt` | 2001–2004 |
| `scb/linda` | `underlag-efterlevandepensionsavgift` | `AEPAVGX` | `underlag-efterlevande-pension-forar` | 2009 |
| `scb/lokal-demokrati` | `politisk-majoritet-annat-parti-fritext` | `Fr1a_9_text` | `politisk-majoritet-annat-parti` | 2024 |
| `scb/mabra` | `scbid` | `ScbId` | `scb-nummer` | 2026 |
| `scb/moms` | `redovisningsmanad-momsregistret` | `RedMan` | `redovisningsmanad` | 1999–2003 |
| `scb/rams` | `antal-sysselsatta-foretaget` | `AntalSyss` | `antal-sysselsatta-foretag-syssreg` | 1985 |
| `scb/rams` | `etableringsgrans` | `RAKS_EtablGrans` | `etableringsgrans-arbmark` | 2019–2021 |
| `scb/slk` | `sjuklon-andra-period` | `sjuk2` | `sjuklon-2` | 2016–2017 |
| `scb/slk` | `sjuklon-forsta-period` | `sjuk1` | `sjuklon-1` | 2016–2017 |
| `scb/slp` | `manadsforman` | `MFormaner` | `manadslon-formaner` | 2014 |
| `scb/slr` | `overenskommen-sysselsattningsgrad` | `anform` | `anstallningsform-hel-del-ovrig` | 2025 |
| `scb/slr` | `sjuklon-andra-period` | `sjab` | `sjuklon-2` | 2016–2017 |
| `scb/slr` | `sjuklon-forsta-period` | `sjukl` | `sjuklon-1` | 2016–2017 |
| `scb/stativ` | `belagenhet-gy-avgangen` | `DeSOgyAvg` | `belagenhet-gy-avg` | 2022–2024 |
| `scb/stativ` | `belagenhet-gy-elev` | `DeSOGy` | `belagenhet-gy` | 2022–2024 |
| `scb/stativ` | `desobostad` | `DeSOBostad` | `belagenhet-for-bostad` | 2022–2024 |
| `scb/stativ` | `desogrund` | `DeSOGrund` | `belagenhet-grundskola` | 2022–2024 |
| `scb/stativ` | `grund-for-bosattning-klassgrupp` | `GFB_KlassGrupp` | `grund-for-bosattning-grupperad` | 2022–2024 |
| `scb/ulf` | `am0040a` | `AM0040A` | `am0040` | 2008–2013, 2016–2017, 2020 |
| `scb/ulf` | `am0254` | `AM0254`, `PLAM0254A` | `stillasittande-arbete` | 2002–2007, 2022, 2025 |
| `scb/ulf` | `am0360a` | `AM0360A` | `otillracklig-ventilation-direkt-intervjuade` | 2010–2011 |
| `scb/ulf` | `annan-nedskarning-inskrankning-make-maka-sambo-2010-2011` | `SM0806A` | `annan-nedskarning-inskrankning-make-maka` | 2010–2011 |
| `scb/ulf` | `antal-invanare-i-kommun-1-jan` | `BA0099` | `antal-invanare-1-jan` | 2002–2005 |
| `scb/ulf` | `antal-invanare-kommun-31-dec` | `BA0098` | `antal-invanare-31-dec` | 2002–2005 |
| `scb/ulf` | `arbetstider-passar-eller-onskas-andra-tider` | `AT0703A` | `forlaggning-av-arbetstid` | 2010–2011 |
| `scb/ulf` | `at0716a` | `AT0716A` | `orsak-vill-ha-andra-tider` | 2010–2011 |
| `scb/ulf` | `civilstand-enligt-rtb` | `BA0021` | `civilstand-ba0021` | 1990–1991, 1993–1995 |
| `scb/ulf` | `faders-nationalitet-2003` | `BA0077` | `faders-nationalitet-2002` | 2003–2007 |
| `scb/ulf` | `fu2112` | `FU2112` | `vardnad-barn-1` | 1993 |
| `scb/ulf` | `inflytande-arbetstempo` | `AM0030A` | `arbetstempo` | 2008–2013, 2016–2017, 2020 |
| `scb/ulf` | `inflytande-over-forlaggning-av-plats-for-arbete` | `AM0072A` | `forlaggning-av-plats-for-arbete` | 2008–2013 |
| `scb/ulf` | `inflytande-over-forlaggning-av-semester` | `AM0070A` | `forlaggning-av-semester` | 2008–2013 |
| `scb/ulf` | `inflytande-planering-av-arbetet` | `AM0020A` | `planering-av-arbete` | 2008–2013, 2016–2017, 2020 |
| `scb/ulf` | `moders-nationalitet-2003` | `BA0078` | `moders-nationalitet-2002` | 2003–2007 |
| `scb/ulf` | `mycket-ensamarbete-pa-arbetsplats` | `AM0390A` | `mycket-ensamarbete` | 2010–2011 |
| `scb/ulf` | `omorganisation-make-maka-sambo-2010-2011` | `SM0807A` | `omorganisation-make-maka` | 2010–2011 |
| `scb/ulf` | `pagaende-studier-3` | `UT2340` | `typ-av-pagaende-studier` | 1980–1985, 1990–1991, 1993–2001 |
| `scb/ulf` | `poststratum` | `poststratum` | `stratum-tidsjamforelse` | 1990–1991, 1993–1995 |
| `scb/ulf` | `sjuknarvaro-senaste-aret` | `AM1023A` | `sjuknarvaro` | 2010–2011 |
| `scb/ulf` | `tk0195` | `TK0195` | `tillgang-till-postombud-1-tk0195` | 1990–1991 |
| `scb/ulf` | `uppsagning-personal-make-maka-sambo-2010-2011` | `SM0802A` | `sm0802` | 2010–2011 |
| `scb/ulf` | `utflyttning-annan-ort-make-maka-sambo-2010-2011` | `SM0803A` | `sm0803` | 2010–2011 |
| `scb/utrikeshandel` | `produktgrupp-spin-2007` | `SPIN2007` | `spin` | 2001–2003, 2005–2008, 2017–2018 |

These suffixes remain but lost the columns or years below. A binding that orders them now belongs
under the new suffix.

| Register | Retained suffix | Column (table) | New suffix | Years |
| --- | --- | --- | --- | --- |
| `scb/aku` | `alnyk83` | `AlYrkStall` (`aku-1987-mars-2005`) | `yrkesstallning-senaste-arbetet` | 1996–2005 |
| `scb/arbetsmiljoundersokningen` | `vriden-arbetsstallning` | `VRIDEROF` (`arbetsmiljoundersokningen`) | `vriderof` | 1997 |
| `scb/hek` | `sarskilt-bostadstillagg-pensionarer` | `IBTPSZ` (`kosthushall`) | `sarskilt-bostadstillagg-pensionarer-hushall` | 1995 |
| `scb/iot` | `familjetyp-bfamtyp` | `Famtyp` (`individer-och-dodsbon`) | `familjetyp-famtyp` | 2025 |
| `scb/rtb` | `lan` | `Lan` (`inrikes-flyttningar-kvartal`) | `lan-efter-inrikes-flytt` | 2026 |
| `scb/rtb` | `lan` | `Lan` (`civilstandsandringar-skilda`) | `lan-vid-civilstandsandring` | 2026 |
| `scb/rtb` | `lan` | `Lan` (`doda-kvartal`) | `lan-vid-dodsfall` | 2026 |
| `scb/rtb` | `lan` | `Lan` (`fodda-kvartal`) | `lan-vid-fodelse` | 2026 |
| `scb/rtb` | `lan` | `Lan` (`invandringar-kvartal`) | `lan-vid-invandring` | 2026 |
| `scb/rtb` | `lan` | `Lan` (`medborgarskapsandringar-kvartal`) | `lan-vid-medborgarskapsandring` | 2026 |
| `scb/rtb` | `lan` | `Lan` (`utvandringar-kvartal`) | `lan-vid-utvandring` | 2026 |
| `scb/slh` | `ssyk3` | `ssyk12_3` (`lonestrukturstatistik-hela-ekonomin`) | `ssyk12-3` | 2014–2015 |
| `scb/slh` | `ssyk4-huvud` | `ssyk12_4` (`lonestrukturstatistik-hela-ekonomin`) | `ssyk12-4` | 2014–2015 |
| `scb/taxeringsutfallet` | `ulagforaldraforsavg-220` | `UlagForaldraForsAvg` (`taxeringsutfallet`) | `ulagforaldraforsavg-tot` | 2014–2020 |
| `scb/yrkesreg` | `ssyk3-nast` | `KU2Ssyk3_2012` (`grundregister-yrkesreg`) | `ku2ssyk3-2012` | 2014–2015 |
| `scb/yrkesreg` | `ssyk3-ovrigt` | `OvrSsyk3_2012` (`grundregister-yrkesreg`) | `ovrssyk3-2012` | 2014–2015 |
| `scb/yrkesreg` | `ssyk3-storsta` | `KU1Ssyk3_2012` (`grundregister-yrkesreg`, `yrkesverksamma`) | `yrke-ssyk3-storsta` | 2014–2015 |
| `scb/yrkesreg` | `ssyk3` | `Ssyk3_2012` (`forvarvsarbetande`, `grundregister-yrkesreg`) | `ssyk3-2012` | 2014–2015 |
| `scb/yrkesreg` | `ssyk4-nast` | `KU2Ssyk4_2012` (`grundregister-yrkesreg`) | `ku2ssyk4-2012` | 2014–2015 |
| `scb/yrkesreg` | `ssyk4-nov2` | `Nov2Ssyk4_2012` (`forvarvsarbetande`, `grundregister-yrkesreg`) | `nov2ssyk4-2012` | 2014–2015 |
| `scb/yrkesreg` | `ssyk4-ovrigt` | `OvrSsyk4_2012` (`grundregister-yrkesreg`) | `ovrssyk4-2012` | 2014–2015 |
| `scb/yrkesreg` | `ssyk4-storsta` | `KU1Ssyk4_2012` (`grundregister-yrkesreg`, `yrkesverksamma`) | `yrke-ssyk4-storsta` | 2014–2015 |
| `scb/yrkesreg` | `ssyk4` | `Ssyk4_2012` (`forvarvsarbetande`, `grundregister-yrkesreg`) | `ssyk4-2012` | 2014–2015 |

A merged variable can list other codes and years than the one removed: check filters, recodes and
mock rules on the column.

## After 0.125.0: the run records the versions behind each result

**MONA (`run.R`).** `targets` keeps a step's result when R or a package changes, and
`run_manifest.json` named only the installed versions. The new `run.R` records them per
result (`built_with`) and names at the end of `run.Rout` the results made with other ones;
it does not stop on them.

1. Note `DATA_DIR`, `PACKAGES`, any `MEMORY_GIB` or `TEMP_DIR`, and a `POLICY` line of the
   project's own with its `PINS` entry, copy the `project-setup` skill's `template/run.R`
   over `run.R` and put them back. If its other `PINS` differ
   from the old file's, do "Re-pin the gate files" too.
2. `Rscript run.R` (a mock run).
3. Tell the researcher to upload `run.R`. Results already in `.regkit\targets\` on MONA
   have no record, so their versions are `"unknown"` until a step is built again; to
   record all of them, delete `.regkit\targets\` (never `.regkit\keys\`) before the run.

## After 0.125.0: export gate 0.17.0

Gate 0.17.0 reads `aggregates` schema 6 and policy `aggregates-min10` version 8. It suppresses
a mean, a standard deviation or a control mean on 1 or 2 units with a non-zero value
(`contributors_too_small`), and a count whose cell key is 0. A published 0 on no non-zero
contributor is flagged `all_zero` for the person approving the export. A project's own policy
may set a floor (`min_cell_count`) above a column's own minimum, such as 20; each figure
takes the larger of the two. Change the pipeline when the project takes that gate ("Re-pin
the gate files"), and copy the `project-setup` skill's `template/src/disclosure.R` over
`src/disclosure.R`. The copy replaces the file: first move any function of the project's own
in it to another file in `src/`, listed in `SRC_FILES` in `src/pipeline.R` so that it is
sourced. A runner server gets the gate with `reg-run update`, and a run awaiting review under
the old gate is submitted again.

The gate reads only the table file it ships (`aggregates.schema.json`), byte for byte but for
line endings. A table file of the project's own, or an edited copy, is refused
(`schema_invalid`), and no setting accepts it. A project with one takes the pinned
`aggregates.schema.json` instead, names it and its hash in `run.R` or `runner.toml`, and
stages each figure in the shipped table of its kind, as the template's `src/staging.R` does,
with what steps 1 and 2 ask of those tables. A figure that no table holds is left out:
request the table shape from the toolkit.

1. In `statistics.parquet`, `statistic` is `mean` or `sd`, and `variable` names what it is
   of: `statistic = "mean_income"` becomes `statistic = "mean"`, `variable = "income"`. Any
   other figure staged as a statistic is refused (`design_invalid`): a share or a count
   belongs in `counts.parquet`, a model's figure in the model files.
2. Every `value`, and the `estimate` of an intercept-only row (a control mean or a weighted
   share, `params_true` 1), needs `nonzero_true`: the persons whose weighted sum of the raw
   variable is not zero (a weight of 0 counts for none), and where the row counts a second
   unit, the fewer of the two. Without it the run is refused (`unsupported_statistic`).
   Merge `dominance_shares(rows, by, value)` on the rows, which now returns it beside the
   shares; pass `shares = FALSE` only for a variable that can be negative. On a control
   mean, merge all its columns. Other coefficient rows are staged as before.
3. A project with its own policy ([own-policy.md](skills/research/references/own-policy.md))
   adds `"min_contributors": 3`, names `aggregates` version 6 under `schema`
   (`policy_schema_mismatch` otherwise), and has `cell_key.key_bits` 26, the only size
   `cell_key.R` makes: the gate refuses any other (`policy_invalid`). Then set the edited
   file's SHA-256 in its `PINS` entry in `run.R`, which otherwise stops the run, or in
   `[gate]` in `runner.toml`, where the server's admin also takes the new file.
4. `reg-mock calibrate` reads a describe package of schema 6 only, and a `describe_data.R`
   generated from now on stops at the start on an older pinned schema: re-pin the gate
   first, then generate it again with `reg-mock describe`.
5. Run the pipeline on mock data (`reg-run local pipeline`, or `Rscript run.R`), then read
   what the gate suppressed: `files[].suppressed` in the export's `receipt.json`. The export
   is in the folder `reg-run local` prints, or in `output/export` for `run.R`.

## After 0.125.0: last year on every file

An order that asked for a steward's whole delivery of a table with a period column got a
file with no row filter, so rows of a later year in the table came with it. Its
`row_filter` now ends at the delivery's last stated day and keeps earlier rows and rows
without a readable period (`keep_undated`). A narrower order, a table without a period
column and a delivery with no stated end are as before.

**MONA.** Upload the new `extract.R` before running such an order: an older one refuses it
(`row_filter has unknown field(s): keep_undated`). An order file made earlier has no filter
and still delivers the later years: make it again and replace it in `orders/`.

1. Remove `delivery.period` from a catalog source whose order file has a `row_filter`:
   `validate`, `order`, `materialize_order` and `reg-mock` refuse it
   (`delivery_in_manifest`). It stays on a source whose order file has none.
2. In `mock_rules.json`, remove `attribute`, `key`, `key_attribute`, `weights`,
   `quantiles` or `zero_rate` from the period column (and spell end column, if any) of
   such a file: the mock draws the row's dates there, as it already did for a narrower
   order. `null_rate` on the period column has no effect there either: the mock draws no
   missing date, while the extract keeps rows without one, so the pipeline must handle a
   missing date itself.
3. Save the order file again (`reg-mock fetch`), then `compile` and `generate`.

## After 0.125.0: FoU company form columns

The business-sector R&D survey (`scb/fou`, `foretagssektorn`) held eleven columns twice: zero-padded
under a labelled variable for 2001 and 2003 (`V0200`), and unpadded under a variable named after the
column (`V200`). For 2005–2015 the unpadded column is now the labelled variable. A binding to the old
id keeps only the other years (2017, and 1999 for `v531`, `v551`, `v552` and `v561`): split it by year.

| Column | Old `binding.variable` suffix | New suffix for 2005–2015 |
| --- | --- | --- |
| `V200` | `v200` | `arbetskraftskostnader` |
| `V203` | `v203` | `konsultarvoden` |
| `V531` | `v531` | `finansieringskalla-sjalvfinansiering-aven-krediter-for-fou` |
| `V536` | `v536` | `finansieringskalla-militara-myndigheter` |
| `V537` | `v537` | `finansieringskalla-svenska-foretag-foretag-inom-egen-koncern` |
| `V551` | `v551` | `finansieringskalla-europeiska-unionen-ramprogram-for-fou` |
| `V552` | `v552` | `finansieringskalla-europeiska-unionen-ovriga-medel-fran-eu` |
| `V554` | `v554` | `finansieringskalla-utlandska-statliga-enheter` |
| `V555` | `v555` | `finansieringskalla-utlandska-enheter-foretag-inom-egen` |
| `V561` | `v561` | `summa-fou-utgifter` |
| `V565` | `v565` | `finansieringskalla-ovriga-internationella-organisationer` |

## After 0.125.0: check bindings against their columns

A 2018 column moved to another variable, and years with no delivery were taken off columns.

**FASIT 2018 `SREDSA`.** It was listed as the gift reduction. It is the reduction for sickness and
activity compensation (skattereduktion för sjuk- och aktivitetsersättning).

| Register | Retained suffix | Column (table) | New suffix | Years |
| --- | --- | --- | --- | --- |
| `scb/fasit` | `skattereduktion-gava` | `SREDSA` (`individregister`) | `skattereduktion-sjuk-aktivitet` | 2018 |

The gift variable has no 2018 left. On a source that holds no other year of it, its binding is refused
(`outside_availability`): remove it. On a wider one it is clipped (`period_clipped`, only an info finding)
and no longer orders `SREDSA`. The catalog has no gift reduction for 2018, and
`skattereduktion-sjuk-aktivitet` is another variable, marked sensitive: bind it only if the researcher says
the study needs it. An analysis run on the old binding used it as the gift reduction: tell the researcher.

**Narrowed years.** Many columns stated one range of years, wider than what was delivered. Each now
states its own years, most of them in `scb/fou` (`foretagssektorn`), `scb/innovation-foretag` (CIS)
and `scb/it-anvandning`, and a few in `scb/agi`, `scb/aku`, `scb/fdb`, `scb/fek`,
`scb/grundskola-elever`, `scb/gymnasieskola-betyg`, `scb/hreg`, `scb/ivp`, `scb/konkurser`,
`scb/ksju`, `scb/rtb` and `scb/utrikeshandel`. Validate and order every source on these registers
again. A source that holds only removed years of a binding's variable is refused
(`outside_availability`): drop the binding or change the years. A wider one is clipped
(`period_clipped`): check that `src/` does not expect the years it leaves out.

## After 0.125.0: FoB activity status 1960

The 1960 census coded the reason for absence or for not working, sickness included, where later
censuses code status or hours. Its activity status is now three variables of its own, marked sensitive;
the old ids keep the later censuses and are no longer marked. On a source that holds only 1960, a
binding to an old id is refused (`outside_availability`); on a wider one it is clipped
(`period_clipped`, only an info finding) and no longer orders 1960. Bind the new id for 1960, and split
the source by year if it also covers a later census.

| Column | Old `binding.variable` suffix | New suffix for 1960 |
| --- | --- | --- |
| `Syss` | `syss` | `sysselsattning-syss` |
| `BFSyss` | `sysselsattning-bostadsforestandare` | `sysselsattning-bostadsforestandare-bfsyss` |
| `BFMakaSyss` | `sysselsattning-bostadsforestandarens-maka` | `sysselsattning-bostadsforestandarens-maka-bfmakasyss` |

## After 0.125.0: computer access 2015

The catalog listed main activity codes (`Anställd`, `Sjukskriven`, …) on
`scb/it-anvandning/tillgang-dator-hemma` for 2015. It now lists the yes/no codes of the same question
in 2013 and 2016: `1` yes, `2` no, `8` don't know, `9` no answer, `blank` not asked.
If a source binds it over 2015:

1. Change code in `src/` that reads the 2015 column as main activity, and tell the researcher to redo
   results made with those labels. No tool refuses such code, and `1` (was `Anställd`) now means yes.
2. Remove the codes only the activity list held (`3` to `7`, `88`, `99`) from `codes`, `map` and
   `weights` in `mock_rules.json`. Check what those say about `1`, `2` and `8`, which now mean something else.
3. Run `reg-mock fetch`, `compile` and `generate` again.

## After 0.125.0: mock spec version 4

`reg-mock generate` refuses a `mock_spec.json` of version 3 (`spec_version`): version 4
writes each code list once, in `code_lists`, which columns name, and keeps no code labels.
Run `reg-mock compile` again and commit the new spec. The new format changes no mock data.

## After 0.125.0: shareholder industry codes

The catalog stated `scb/aktieagarstatistik/foretagets-bransch-naringsgren` (`Ng1`) as SNI 2007 in
every year. Its codes are SNI 92 in 2000–2001, SNI 2002 in 2002–2006 and SNI 2025 in 2026; only
2007–2025 are SNI 2007. A binding pinned to `class/sni/sni2007` now orders 2007–2025 only: a wider
source is clipped (`period_clipped`), and one that holds only other years is refused. Remove the pin,
or split the source by version. If a source holds other years than 2007–2025, run `reg-mock fetch`,
`compile` and `generate` again, and check the codes in a `filter` on the binding and in `codes`,
`map` and `weights` in `mock_rules.json`. An analysis that read the other years as SNI 2007 read
them wrong: tell the researcher.

## After 0.125.0: mock codes from classifications

A column the catalog links to a classification (ICD, ATC, KVÅ) but lists no codes for now
draws from the classification's codes without a rule. `reg-mock fetch` saves each such
classification whole in `.regkit/mock/answers/classifications/`. Nothing reads
`.regkit/mock/answers/prefixes/` any more: delete it.
`compile` refuses answers saved by 0.125.0 (`api_version`, "After 0.125.0: catalog API 12"):
run `reg-mock fetch`, `compile` and `generate` again, and commit the answers and the
spec. Each drawn code is as likely as the next (`codes_drawn`): where the analysis selects
codes, state them in `mock_rules.json` (`codes`, `codes_from` or `weights`). An analysis
step that expected made-up values in such a column now reads codes.

## After 0.125.0: classification links that did not fit

The catalog linked these columns to a classification whose codes they do not hold, or hold with other
meanings. The columns keep their own code lists; only the link is gone, or changed.

| `binding.variable` under `scb/`                                        | Years            | No longer linked to      |
| ---------------------------------------------------------------------- | ---------------- | ------------------------ |
| `aes/dropeduclevel`, `aes/fedlevel`, `aes/hogsta-utbildningsniva-isced` | 2016            | `class/isced/isced2011`  |
| `aes/fedfield`, `aes/inriktning-icke-formell-forsta-slumpvalda-aktivitet`, `aes/inriktning-icke-formell-andra-slumpvalda-aktivitet` | 2022 | `class/isced/isced-f2013` |
| `investeringsenkaten/funktionell-bransch`, `investeringsenkaten/institutionell-bransch` | 2013–2018 | `class/sni/sni2007` |
| `ivp/naringsgren-arbetsstalle-enligt-nr`, `ivp/naringsgren-verksamhetsenhet-enligt-nr` | 2008–2024 | `class/sni/sni2007` |
| `ksju/naringsgrupp`                                                    | 2009, 2011       | `class/sni/sni2007`      |
| `ksju/naringsgrupp-snigrupp`                                           | 2009–2023        | `class/sni/sni2007`      |
| `nystartade-foretag-kvartal/naringsgren-for-statistiken`               | 2013–2025        | `class/sni/sni2007`      |
| `rpu/astsnig07`                                                        | 2008–2020        | `class/sni/sni2007`      |
| `rpu/grov-sektorindelning`                                             | 1998             | `class/sektor/sektorkod` |
| `rams/sektorkod`, in `individer` only (`arbetsstallen` keeps the link) | 2002             | `class/sektor/sektorkod` |
| `yrkesreg/sektorkod-2`                                                 | 2024             | `class/sektor/sektorkod` |
| `it-anvandning/naringsgren-for-statistiken-huvudsaklig`                | 2026             | `class/sni/sni2007` (now `class/sni/sni2025`) |

1. A binding here pinned to the classification named no longer covers those years: a wider source is
   clipped (`period_clipped`), and one that holds only those years is refused. Remove the pin, or
   split the source.
2. These are now integers: `aes/fedfield` and `aes/inriktning-icke-formell-forsta-slumpvalda-aktivitet`
   (2022), `ksju/naringsgrupp` (2006–2009 and 2011) and `ksju/naringsgrupp-snigrupp` (2006–2023), both
   `decimal` before, `rams/sektorkod` (2002, `individer`) and `rpu/grov-sektorindelning` (1998). Remove a `"type"`
   on such a binding unless it records how your file stores the column. If a source holds one of the
   columns and years in the table, run `reg-mock fetch`, `compile` and `generate` again.
3. An analysis that read these codes as the classification's (a grouping by section or level, a label
   join) read them wrong: tell the researcher.

## After 0.125.0: amounts typed as numbers

The catalog typed these amount, point and hour columns as text in years where the delivered files
hold numbers.

| `binding.variable` under `scb/`                                                  | Years now numbers |
| -------------------------------------------------------------------------------- | ----------------- |
| `fou/arbetskraftskostnader`, `fou/konsultarvoden`, `fou/summa-fou-utgifter`, `fou/ovriga-driftkostnader-utom-konsultarvoden`, and `fou/finansieringskalla-…` for the EU framework programmes, other EU funds, foreign state units and own funds | 2005–2013 (operating costs also 1999) |
| `fou/finansieringskalla-…` for military authorities, Swedish companies in the own group, foreign units in the own group and other international organisations | 2005–2011 |
| `innovation-foretag/utgifter-…`, `innovation-foretag/totala-innovationsutgifter`, `innovation-foretag/innovationsutgifter-…` | the survey waves up to 2010–2012 that were text, and 2016–2020 |
| `gymnasieskola-betyg/kurspoang`, in the course grades table (the school-leaving certificate table stays text) | 1997/98–2003/04 |
| `gymnasieskola-betyg/elevtim`                                                    | 1997/98–2000/01   |
| `komvux/avklarade-undervisningstimmar`                                           | 1988 to spring 1997, not spring 1990, autumn 1995 or autumn 1996 |

1. A binding with `"type": "text"` on one of these columns now gets the warning
   `binding_type_differs`. Remove the `type` for the listed years, unless it records how your file
   stores the column (`stored.type`). The R&D survey's 2015 and later years are still text.
   A source that also holds a year still text cannot go without a type: `compile` refuses it
   (`column_types_disagree`). Keep `"type": "text"` there, or split the source by year.
2. Run `reg-mock fetch`, `compile` and `generate` again: these columns are now mocked as numbers.
3. Change code in `src/` that parses the column from text, if it fails on a number.

## After 0.125.0: SUN 2000 levels and SNI 2025 `00000`

`class/sun/sun2000-niva` gained SCB's two-digit level, and `00000` is now a missing-value code in the
SNI 2025 columns that list it. Apply where a source holds one of these:

1. `scb/aku/hogsta-utb-ej-utbreg` over 2017–2019 lists no codes of its own, so the mock draws them from
   SUN 2000: two-digit codes now, one-digit before. Run `reg-mock fetch`, `compile` and `generate`
   again, commit `.regkit/mock/answers/classifications/` with the spec, and check a `filter` on the
   binding and `codes` in `mock_rules.json`.
2. `scb/aktieagarstatistik/foretagets-bransch-naringsgren` or
   `scb/nystartade-foretag-kvartal/ngs-sni2025` over 2026: run the same commands. `compile` refuses
   `weights` that name `00000` (`weights_code_sentinel`): remove it there, and use `null_rate` for the
   share of missing values. Change analysis code that counts `00000` as an industry.

## After 0.125.0: veterinary ATC codes

`class/atc/atc` held the veterinary classification ATCvet (codes on `Q`) beside the human one. It
now holds the human codes alone, and ATCvet is `class/atcvet/atcvet`, which no column is linked to.
The columns linked to `class/atc/atc` are `sos/lmed/atc`, `sos/mfr/atc`, `sos/par/atc-koder-atgard`,
`sos/par/atc-koder-diagnos-yttre-orsak`, `sos/par/lt-atc`, `fohm/nvr/vaccin` and
`lakemedelsverket/biverkningar/atc-kod-4-pos`.

1. `validate` now refuses a `filter` code or prefix on `Q` on these (`filter_code_unknown`,
   `filter_prefix_unknown`): remove it.
2. If a source binds one, run `reg-mock fetch`, `compile` and `generate` again: mock data no longer
   draws veterinary codes. Commit `.regkit/mock/answers/classifications/` with the spec, and remove
   a `Q` code from `codes` and `weights` in `mock_rules.json`.

## After 0.125.0: never attended school

Some codes in the ULF education level columns are no SUN 2000 level and are now missing-value codes:

- `0` (never attended school) in `scb/ulf/sun2000niva`, `scb/ulf/utbildningsniva-sun2000-ut3014`,
  and to 2014 in `scb/barn-ulf/bakgrund-utbildningsniva-foralder-ulf` and
  `scb/barn-ulf/bakgrund-utbildningsniva-foralderns-make`;
- `21` (unknown) in `scb/ulf/sun2000niva`, and `5` (unknown) there through 2009.

1. If a source binds one, run `reg-mock fetch`, `compile` and `generate` again. `compile` refuses
   `weights` that name such a code (`weights_code_sentinel`): remove it there, and use `null_rate`
   for the share of missing values. A `filter` may still list the codes.
2. An analysis that reads `0` as a level of its own keeps doing so on the real data. Tell the
   researcher that the mock data holds these codes only as its missing values.

## After 0.125.0: catalog API 12

`reg-mock` now reads answers of one catalog API major only, 12 (`meta.api_version`). `fetch`
refuses a catalog of another (`api_version`), and `compile`, `describe` and `calibrate`
refuse answers saved from one, so answers an earlier release saved must be fetched again.

1. Run `reg-mock fetch`, `compile` and `generate`, and commit the answers and the spec.
2. A data holder's catalog that still runs 0.125.0 or older has an older API, and `fetch`
   refuses it until the data holder updates it. Until then leave `.regkit/mock/` as it is and
   tell the researcher: mock files already generated still work, but no new mock,
   describe script or calibration can be made for this project. An order file can still
   be made with "Generate order" on the data holder's site.

## After 0.125.0: more missing-value codes

These codes are now missing-value codes, some only in some years (the catalog's `values` say which).

| Code    | Columns under `scb/` |
| ------- | -------------------- |
| `00000` | `bas/astngs25`, `branslestatistik/naringsgren-arbetsstalle`, `fob/naringsgren-5-sifferniva`, `moms/naringsgren-sni-2002`; `rams/` `astsni07`, `ftgsni02`, `ftgsni69`, `ftgsni92`, `naringsgren-huvud`, `naringsgren-huvud-sni2002`, `naringsgren-huvud-sni92`, `naringsgren-stat-huvud` |
| `*`     | `frida/sun2000niva-old`, `slh/sun2000grp`, `slh/sun2000niva-old-66`, `slh/sun2000niva-old-774`; `yrkesreg/` `sun2000niva-old`, `sun2020niva-old`; `stativ/` `faderns-utbildningsniva`, `hutbsunnivafar`, `hutbsunnivamor`, `sun-niva-old-mor`, `sun2000niva-oldfar`, `sun2000niva-oldmor` |
| `9`     | `slh/sun2000niva-old-66`, `slh/sun2000niva-old-774` |

1. If a source binds one, run `reg-mock fetch`, `compile` and `generate` again: the mock draws the
   code only as a missing value. `compile` refuses `weights` that name it (`weights_code_sentinel`):
   remove it there, and use `null_rate` for the share of missing values. A `filter` may still list it.
2. Change analysis code in `src/` that counts the code as a category.

## After 0.125.0: SUN levels typed as text

`scb/yrkesreg/sun2000niva-old` is now text in every year (integer in 2001–2017 before), and so is
`scb/slr/utbildningens-niva` in 2025. If a source binds one over those years:

1. Remove `"type": "integer"` from the binding (`binding_type_differs`) unless it records how your
   file stores the column (`stored.type`).
2. Run `reg-mock fetch`, `compile` and `generate` again, and change code in `src/` that reads the
   column as a number.

## After 0.125.0: more filters are checked

Many columns that listed no codes now link to a classification: industry (SNI), occupation (SSYK) and
education (SUN) columns in `sos/lova`, `scb/hreg`, `scb/lisa`, `scb/lsum`, `scb/stativ` and other
registers. A `filter` there passed with the warning `filter_codes_unchecked`; a code or prefix that
the classification does not hold is now refused (`filter_code_unknown`, `filter_prefix_unknown`).

Run `validate`. Look up a refused entry with `values`, then correct or remove it. If the delivery
does write that code, remove the `filter` and select the rows in the analysis. If an extract was
already delivered with the filter, tell the user to check its row counts.

A mock of such a column with no codes of its own now draws the classification's codes
("After 0.125.0: mock codes from classifications").

## After 0.125.0: oil company names are identifiers

`scb/oljeleveranser-kommunvis/bolag` is now an identifier in every year, not only 2024–2025. If a
source orders it over 2004–2023, remove `codes_from` (`identifier_codes`) and `weights`
(`weights_not_coded`) from the column in `mock_rules.json`, then run `reg-mock fetch`, `compile` and
`generate` again: the mock draws ids there.

## After 0.126.0: project 11.1.0

`project_data.json` is read at `11.1.0` only. A source's `unit` now also takes `workplace`,
`activity-unit`, `household-or-family`, `school`, `property`, `dwelling`, `assessment-unit` and
`other`.

1. Check that the serving catalog answers `meta.project_schema_version` `11.1.0`. If it does not,
   stop and tell the user, and change nothing: a steward's server on an older toolkit reads an
   older version only.
2. Set `schema_version` to `11.1.0`. The project's hash changes.
3. A source that states `person` or `firm` for rows about something else, as a table with one row
   per workplace or school: set `unit` to that kind (`show <table>` gives it where the row key
   settles it; else ask the user). In its `mock_rules.json` entry, remove any attribute of a person
   or firm (`person_key`, `firm_key`, `sex`, `county`, ...; `attribute_unit`), a
   `rows_per_unit.per_key` (`key_unit`) with every column rule's `key` and `key_attribute`
   (`key_without_rows`), and that pool under `keys` if nothing else uses it. Where it stated
   `person`:
   - With a `unit_key`, its `describe_data.R` counted those ids as persons: **tell the user**
     before a package it made is used or shared further, and make the script again.
   - Check that `src/pipeline.R` did not pass its ids to `prepare_keys()` as person ids, where
     they pass the person floor. If it did, pass them under the kind's name (the `research`
     skill) and **tell the user** which results counted them as persons.
4. Run `reg-mock fetch`, `compile` and `generate` again. Commit the answers and `mock_spec.json`.
   Mock ids of such a source no longer join person or firm tables.

## After 0.126.0: classification by variable

The catalog now takes a variable's classification from the variable and the names of its code lists,
and links it only where every code of the lists is in that version. Links came, went and moved to
another edition. A column that lost its link keeps its own code list.

| `binding.variable` under `scb/`                                 | Years                             | No longer linked to                                            |
| --------------------------------------------------------------- | --------------------------------- | -------------------------------------------------------------- |
| `aes/fedfield`                                                  | 2011–2012                         | `class/sun/sun2000-inriktning`                                 |
| `aes/inffield`                                                  | 2011–2012                         | `class/sun/sun2000-inriktning`                                 |
| `aes/inffield2`                                                 | 2011–2012                         | `class/sun/sun2000-inriktning`                                 |
| `aku/hogsta-utb-ej-utbreg`                                      | 2013–2019, 2021–2026              | `class/sun/sun2000-niva`, `class/sun/sun2020-niva`             |
| `aku/husni`                                                     | 1987–1988                         | `class/sni/sni1969`                                            |
| `aku/utb41524k`                                                 | 2013–2019                         | `class/sun/sun2000-inriktning`                                 |
| `aku/utb71524k`                                                 | 2013–2020                         | `class/sun/sun2000-inriktning`, `class/sun/sun2020-inriktning` |
| `cfl/folkbokforingskommun`                                      | 2006                              | `class/lkf/lkf2007`                                            |
| `fasit/blk`                                                     | 2009                              | `class/lkf/lkf1999`                                            |
| `fasit/naringsgren-individ-kontrolluppgiftsregistret`           | 2008                              | `class/sni/sni2007`                                            |
| `fek/bransch`                                                   | 2003–2006                         | `class/sni/sni2002`                                            |
| `fek/naringsgren`                                               | 2003–2006                         | `class/sni/sni2002`                                            |
| `fek/naringsgren-statistiken`                                   | 2007                              | `class/sni/sni2007`                                            |
| `fek/ng-ej-aktuell`                                             | 2007                              | `class/sni/sni2007`                                            |
| `folkhogskolan/kursort-folkhogskolan`                           | 2013                              | `class/lkf/lkf2013`                                            |
| `fordonsreg/kommun`                                             | 1980                              | `class/lkf/lkf1981`                                            |
| `foretagsreg/sateskommun`                                       | 1999                              | `class/lkf/lkf1999`                                            |
| `foretagsreg/sektortillhorighet`                                | 1999                              | `class/sektor/sektor2000`                                      |
| `foretagsstatistik/naringsgren-sni5`                            | 1997                              | `class/sni/sni1992`                                            |
| `frida/fodelselan`                                              | 2000                              | `class/lkf/lkf2000`                                            |
| `frida/sateskommun-blk`                                         | 2006                              | `class/lkf/lkf2006`                                            |
| `frida/sateskommun-blkftg`                                      | 2006                              | `class/lkf/lkf2006`                                            |
| `grundskola-ak9/folkbokforingskommun`                           | 1997–1998                         | `class/lkf/lkf1998`                                            |
| `grundskola-ak9/kommun`                                         | 1997–1998                         | `class/lkf/lkf1998`                                            |
| `grundskola-prov-ak9/kommun`                                    | 2005                              | `class/lkf/lkf2005`                                            |
| `gymnasieskola-betyg/kommun`                                    | 1990–1991, 1993–1994, 1996–1998   | `class/lkf` (3 editions)                                       |
| `hek/fors`                                                      | 2005                              | `class/lkf/lkf2005`                                            |
| `hek/naringsgren-bngr2`                                         | 1996–1998, 2007–2013              | `class/sni/sni1992`, `class/sni/sni2007`                       |
| `hek/naringsgren-tvasifferniva-kosthushallsforestandare`        | 2007–2010, 2012–2013              | `class/sni/sni2007`                                            |
| `hogutbildade-utrikes-fodda/yrke-matveckan`                     | 2004                              | `class/ssyk/ssyk2012`                                          |
| `hreg/hemortskommun`                                            | 2007                              | `class/lkf/lkf2006`                                            |
| `intradet-pa-arbetsmarknaden/yrke-matveckan`                    | 2014                              | `class/ssyk/ssyk2012`                                          |
| `investeringsenkaten/bkbyggm`                                   | 2007–2010                         | `class/lkf/lkf2007`, `class/lkf/lkf2008`, `class/sni/sni2007`  |
| `investeringsenkaten/bkelinst`                                  | 2007–2010                         | `class/lkf/lkf2007`, `class/lkf/lkf2008`, `class/sni/sni2007`  |
| `iot/utbildningens-niva-och-inriktning`                         | 1991–1995, 1997                   | `class/sun/sun1996`                                            |
| `isen/kommun-for-arbetsstalle`                                  | 2006                              | `class/lkf/lkf2006`                                            |
| `ivp/asni`                                                      | 2013–2024                         | `class/sni/sni2007`                                            |
| `ivp/naringsgren-verksamhetsenhet`                              | 2013–2017                         | `class/sni/sni2007`                                            |
| `ivp/vsni-4027`                                                 | 2013–2017, 2021–2024              | `class/sni/sni2007`                                            |
| `klk/naringsgren`                                               | 2009–2025                         | `class/sni/sni2007`                                            |
| `klp/naringsgren-sni-92`                                        | 2003                              | `class/sni/sni1992`                                            |
| `klr/landsting`                                                 | 2019                              | `class/lkf/lkf2019`                                            |
| `klr/landstingskod`                                             | 1999–2013, 2016–2017              | `class/lkf` (17 editions)                                      |
| `klr/region`                                                    | 2022, 2024–2025                   | `class/lkf` (3 editions)                                       |
| `kompletterande-utbildning/kommun`                              | 2011                              | `class/lkf/lkf2011`                                            |
| `komvux-anpassad/hemkommun`                                     | 2002, 2006                        | `class/lkf/lkf2002`, `class/lkf/lkf2006`                       |
| `komvux-sfi/hemkommun`                                          | 1996–1997, 2001–2003, 2005–2007   | `class/lkf` (4 editions)                                       |
| `komvux-sfi/skolenhet-kommun`                                   | 2005–2007                         | `class/lkf/lkf2006`, `class/lkf/lkf2007`                       |
| `komvux/folkbokforingskommun`                                   | 1997–1998, 2006                   | `class/lkf/lkf1998`, `class/lkf/lkf2007`                       |
| `komvux/skolkommun`                                             | 2002                              | `class/lkf/lkf2002`                                            |
| `ks/kommun`                                                     | 2007                              | `class/lkf/lkf2007`                                            |
| `kv/kommun`                                                     | 2007                              | `class/lkf/lkf2007`                                            |
| `kv/lan-arbetsstalle`                                           | 2007                              | `class/lkf/lkf2007`                                            |
| `linda/bkungr-4027`                                             | 2003                              | `class/sni/sni2002`                                            |
| `linda/naringsgren-bngr-sni2002`                                | 2003                              | `class/sni/sni2002`                                            |
| `linda/ssyk3-storsta`                                           | 1999                              | `class/ssyk/ssyk1996`                                          |
| `linda/utbildningens-niva-och-inriktning`                       | 1991–1995                         | `class/sun/sun1996`                                            |
| `lisa/naringsgren-for-statistiken-huvudsaklig-ast-sni2007`      | 2007                              | `class/sni/sni2007`                                            |
| `lisa/naringsgren-for-statistiken-huvudsaklig-astsni69`         | 1990                              | `class/sni/sni1969`                                            |
| `lisa/naringsgren-for-statistiken-nast-storsta-ku2astsni2007`   | 2007                              | `class/sni/sni2007`                                            |
| `lisa/naringsgren-for-statistiken-tredje-storsta-ku3astsni2007` | 2007                              | `class/sni/sni2007`                                            |
| `lisa/naringsgren-storsta-forvarvskalla-ku1astsni2007`          | 2007                              | `class/sni/sni2007`                                            |
| `manel/kommun`                                                  | 2006                              | `class/lkf/lkf2006`                                            |
| `miljorakenskaper/naringsgren`                                  | 2003–2019                         | `class/sni/sni2007`                                            |
| `moms/sateskommun`                                              | 2005–2006                         | `class/lkf/lkf2005`, `class/lkf/lkf2006`                       |
| `offentligt-agda-foretag/kommun`                                | 2020–2021                         | `class/lkf/lkf2021`                                            |
| `pin/blankettnummer`                                            | 2011–2015                         | `class/sni/sni2007`                                            |
| `rams/naringsgren-huvud`                                        | 1985–1993                         | `class/sni/sni1969`                                            |
| `rpu/folkbokforingskommun`                                      | 1995–1996                         | `class/lkf/lkf1996`                                            |
| `rpu/skolkommun-gymnasieskola-hosttermin`                       | 1997                              | `class/lkf/lkf1998`                                            |
| `rpu/skolkommun-komvux-hosttermin`                              | 1997                              | `class/lkf/lkf1998`                                            |
| `rpu/skommun`                                                   | 1999–2000                         | `class/lkf/lkf2000`, `class/lkf/lkf2001`                       |
| `ssv/folkbokforingskommun`                                      | 1997–1998                         | `class/lkf/lkf1998`                                            |
| `stativ/afyrke`                                                 | 2014–2023                         | `class/ssyk/ssyk2012`                                          |
| `stativ/yrke-vid-arbetstillstand`                               | 2014–2023                         | `class/ssyk/ssyk2012`                                          |
| `taxeringsutfallet/kommun`                                      | 2018–2020                         | `class/lkf` (3 editions)                                       |
| `ulf/folkbokforingsforsamling`                                  | 1983, 2002, 2006, 2009, 2011–2014 | `class/lkf` (7 editions)                                       |
| `ulf/mantalsskrivningslan-kommun-fors`                          | 1983                              | `class/lkf/lkf1983`                                            |
| `ureg/utbildningens-niva-och-inriktning-hutcsun`                | 1990 on                           | `class/sun/sun1996`                                            |
| `ureg/utbildningens-niva-och-inriktning-hutxsun`                | 1990 on                           | `class/sun/sun1996`                                            |

These moved to the edition their code list is named for:

| `binding.variable` under `scb/`                         | Years | Was                 | Now                 |
| ------------------------------------------------------- | ----- | ------------------- | ------------------- |
| `fek/sateskommun`                                       | 2023  | `class/lkf/lkf2022` | `class/lkf/lkf2023` |
| `frida/lan-kommun-och-forsamling`                       | 2022  | `class/lkf/lkf2025` | `class/lkf/lkf2022` |
| `kommunalekonomisk-utjamning/kommun`                    | 2019  | `class/lkf/lkf2018` | `class/lkf/lkf2019` |
| `kommunalekonomisk-utjamning/landstingsnamn-i-kortform` | 2019  | `class/lkf/lkf2018` | `class/lkf/lkf2019` |
| `komvux-sfi/skolenhet-kommun`                           | 2024  | `class/lkf/lkf2025` | `class/lkf/lkf2024` |
| `lor/kommun-for-arbetsstalle`                           | 2025  | `class/lkf/lkf2024` | `class/lkf/lkf2025` |
| `lor/kommun-for-arbetsstalle`                           | 2026  | `class/lkf/lkf2024` | `class/lkf/lkf2026` |
| `lsum/lan`                                              | 2022  | `class/lkf/lkf2022` | `class/lkf/lkf2023` |
| `rpu/folkbokforingskommun`                              | 2024  | `class/lkf/lkf2024` | `class/lkf/lkf2025` |
| `rpu/skommunht`                                         | 2024  | `class/lkf/lkf2024` | `class/lkf/lkf2025` |
| `yrkeshogskolan/folkbokforingskommun-kommun`            | 2024  | `class/lkf/lkf2025` | `class/lkf/lkf2024` |

1. A binding pinned to a classification or edition the column is no longer linked to no longer
   covers those years: a wider source is clipped (`period_clipped`), and one that holds only those
   years is refused. Remove the pin, or split the source.
2. A `filter` on a newly linked column, listed here or not, passed with the warning
   `filter_codes_unchecked`; a code or prefix the classification does not hold is now refused
   (`filter_code_unknown`, `filter_prefix_unknown`). Run `validate`, then correct or remove it. If
   the delivery does write that code, remove the `filter` and select the rows in the analysis.
3. Many more codes are marked as missing values, on columns listed here and others (`values` says
   which). Where `compile` refuses `weights` in `mock_rules.json` that name one
   (`weights_code_sentinel`), remove it there and use `null_rate`. A `filter` may still list it.
   Change analysis code in `src/` that counts such a code as a category.
4. Newly linked columns can change published type. In 2024 to 2026 these are `text` where they were
   `integer`: `juridisk-form` in `annan-pedagogisk-verksamhet`, `anpassad-grundskola`,
   `anpassad-gymnasieskola`, `forskola`, `forskoleklass`, `fritidshem`, `grundskola-ak9`,
   `grundskola-betyg-ak6`, `grundskola-elever`, `grundskola-prov-ak3`, `grundskola-prov-ak6`,
   `grundskola-prov-ak9`, `gymnasieskola-betyg`, `gymnasieskola-elever`, `komvux-sfi`,
   `specialskola`, and `gymnasieskola-sokande/juridisk-form-jurform`, `lararreg/jurform` and
   `frida/agarkontroll`. `foretagsreg/sektortillhorighet` is `integer` in 1999, the year it lost its
   link. If `validate` reports `binding_type_differs` on one of these or on a column named above,
   remove `"type"` unless it records how your file stores the column (`stored.type`). Change code in
   `src/` that reads one of these columns as the other type.
5. If a source holds one of the columns named above, run `reg-mock fetch`, `compile` and `generate`
   again. An analysis that read lost codes as the classification's (a grouping by section or level,
   a label join) may have read them wrong: tell the researcher.
6. These newly linked columns have no code list in some years, so the mock now draws the
   classification's codes there (`codes_drawn`): `bonus-oregelbundna/naringsgren`, `fasit/bngr`,
   `fek/naringsgren-3`, `frida/bngr`, `hek/naringsgren-for-individ`,
   `hek/naringsgren-individ-storsta-anstallning-sni2002-sni2007`, `ireg/naringsgren`,
   `klp/naringsgren-sni-92`, `kls/sni92`, `kommunalekonomisk-utjamning/lanskod-fyrstallig`,
   `kust-strander-oar/kommunnamn`, `livsmedelsforsaljning/naringsgren-statistiken-fe`, `manel/ng`,
   `moms/naringsgren-for-statistiken`, `moms/naringsgren-vid-momsdeklarationens-matchning-mot-fdb`,
   `offentligt-agda-foretag/naringsgren-for-statistiken-huvudsaklig`, `pin/naringsgren-aktsni92`,
   `slp/naringsgren-arbetsstalle`, and in `ksju/` `naringsgren-bgr98`, `naringsgren-bgr98n`,
   `naringsgren-bgr98t`, `naringsgren-bgr98u`, `naringsgren-bgr98x`, `naringsgren-ng1`,
   `naringsgren-nggr1`, `naringsgren-nggr2`, `naringsgren-ngs1`. If a source holds one, run
   `reg-mock fetch`, `compile` and `generate` again, and where the analysis selects codes, state
   them in `mock_rules.json` (`codes`, `codes_from` or `weights`).

## Smaller plugin install (optional)

A marketplace added without `--sparse` is a clone of the whole repository (about 760 MB in
Claude Code, 1.5 GB in Codex). It keeps working, and updating keeps it whole. To shrink
it, add the marketplace again. These are the user's to run, in a terminal.

Claude Code:

```sh
claude plugin marketplace remove regkit
claude plugin marketplace add adamaltmejd/regkit --sparse .claude-plugin plugins/regkit
claude plugin install regkit@regkit
```

The removal uninstalls the plugin, so the last line installs it again, and it takes the
marketplace's own settings with it: turn auto-update on again if you had it on. The plugin
has no options of its own to set. Where a project enables the plugin in its
`.claude/settings.json`, run these in that folder with `--scope project` on the last two
lines and commit the file; its other settings stay.

Codex, where the plugin stays installed and enabled:

```sh
codex plugin marketplace remove regkit
codex plugin marketplace add adamaltmejd/regkit --sparse .agents/plugins --sparse plugins/regkit
```
