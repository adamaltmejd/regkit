# Rehearsal before a MONA visit

Run this before uploading a changed `extract.R` or `census.R`. `rehearsal.R` runs both
scripts, as they are, against a throwaway SQL Server on invented tables: each SQL type and
period encoding, period and spell filters with `keep_undated`, code and packed-code
filters, a manual column, `char` trimming, a stale view, the refusals, and a census and
its rerun under a login that cannot read view definitions. It is a step by hand, never a
CI test, and no real data or steward name goes near it.

The server is a machine of its own, deleted afterwards. The script drops and creates the
database `rehearsal` and the login `rehearsal_reader` there.

1. SQL Server 2022 (Developer edition) with SQL authentication, and "ODBC Driver 18 for
   SQL Server". Both are Microsoft's packages (`mssql-server`, `msodbcsql18` from
   packages.microsoft.com; Ubuntu 22.04 for the 2022 server), and installing them accepts
   Microsoft's license terms.
2. R with `DBI`, `odbc`, `jsonlite`, `haven` and `arrow`.
3. From a checkout, or a copy of `reg_mona_runner/`:

   ```sh
   REHEARSAL_SA_PASSWORD=... Rscript reg_mona_runner/rehearsal/rehearsal.R
   ```

   `REHEARSAL_SERVER` names another server than `localhost`. It prints both consoles,
   one `ok` or `FAIL` line per check, and exits 1 when any check fails.

A pass is not proof of a MONA run. MONA's Windows, its R code page (1252), its file
system, its sign-in (`Trusted_Connection`), its driver build and the size of its tables
stay untried.
