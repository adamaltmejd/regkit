# Rehearsal before a MONA visit

Run this before uploading a changed `extract.R` or `census.R`. `rehearsal.R` runs both
scripts, as they are, against a throwaway SQL Server on invented tables, under a login
that cannot read view definitions. It covers:

- `extract.R`: `.csv`, `.parquet` and `.dta` of the SQL types that
  [DESIGN.md](../DESIGN.md)'s "Types per format" table names (of its "any other", only
  `money` and `smallmoney`), each period encoding, period and spell filters with
  `keep_undated`, code and packed-code filters, a manual column, a resumed order, and the
  refusals of a stale view, a missing or drifted column, a type a format does not map and
  a key that is no whole number.
- `census.R`: views and base tables, `census.csv`, and a rerun.

It is a step by hand, never a CI test, and no real data or steward name goes near it.

The server is a machine of its own, deleted afterwards. The script drops and creates the
database `rehearsal` and the login `rehearsal_reader` there, and stops on a server that
holds another database.

1. SQL Server 2022 (Developer edition) with SQL authentication, and "ODBC Driver 18 for
   SQL Server". Both are Microsoft's packages (`mssql-server`, `msodbcsql18` from
   packages.microsoft.com; Ubuntu 22.04 for the 2022 server), and installing them accepts
   Microsoft's license terms.
2. R with `DBI`, `odbc`, `jsonlite`, `haven` (2.6 or later) and `arrow`, and the locale `sv_SE.CP1252`
   (`sudo localedef -i sv_SE -f CP1252 sv_SE.CP1252`): the script runs `extract.R` and
   `census.R` in code page 1252, as MONA's R does, and stops without it.
3. From a checkout, or a copy of `reg_mona_runner/`:

   ```sh
   REHEARSAL_SA_PASSWORD=... Rscript reg_mona_runner/rehearsal/rehearsal.R
   ```

   `REHEARSAL_SERVER` names another server than `localhost`. It prints both consoles,
   one `ok` or `FAIL` line per check, and exits 1 when any check fails.

A pass is not proof of a MONA run. MONA's Windows (code page 1252 is tried through a
Linux locale only), its file system, its sign-in (`Trusted_Connection`), its driver
build, its server settings and the size of its tables stay untried.
