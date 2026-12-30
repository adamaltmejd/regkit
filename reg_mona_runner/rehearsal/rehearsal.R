# rehearsal.R: runs extract.R and census.R against a throwaway SQL Server on invented
# tables, before a MONA visit (README.md beside this file). Not a test: no CI runs it.
#
#   REHEARSAL_SA_PASSWORD=... Rscript reg_mona_runner/rehearsal/rehearsal.R
#
# It drops and creates the database `rehearsal` and the login `rehearsal_reader` on
# REHEARSAL_SERVER (default localhost) and stops on a server that holds another database.
# Prints one line per check and exits 1 when any fails. Expected values are stated here by
# hand.

self <- sub("^--file=", "", grep("^--file=", commandArgs(FALSE), value = TRUE)[1])
runners <- dirname(dirname(normalizePath(self)))
server <- Sys.getenv("REHEARSAL_SERVER", "localhost")
password <- Sys.getenv("REHEARSAL_SA_PASSWORD")
stopifnot("set REHEARSAL_SA_PASSWORD" = nzchar(password))
reader_password <- paste0("Rr1-", paste(sample(c(letters, 0:9), 20, TRUE), collapse = ""))

failures <- 0L
check <- function(what, got, want) {
  ok <- identical(got, want)
  cat(if (ok) "ok    " else "FAIL  ", what, "\n", sep = "")
  if (!ok) {
    failures <<- failures + 1L
    cat("      want: ", deparse(want), "\n      got:  ", deparse(got), "\n", sep = "")
  }
}

# ---- The server ---------------------------------------------------------------------

odbc_args <- function(database, user, pwd) {
  list(
    Driver = "ODBC Driver 18 for SQL Server", Server = server, Database = database,
    UID = user, PWD = pwd, TrustServerCertificate = "yes"
  )
}
connect <- function(database) {
  do.call(DBI::dbConnect, c(list(odbc::odbc()), odbc_args(database, "sa", password), encoding = "UTF-8"))
}
run <- function(con, ...) for (sql in c(...)) DBI::dbExecute(con, sql, immediate = TRUE)

master <- connect("master")
# This signs in as sa and drops things: only ever on a throwaway server.
others <- DBI::dbGetQuery(master, "SELECT name FROM sys.databases WHERE database_id > 4 AND name <> N'rehearsal'")$name
if (length(others)) stop("the server holds other databases: ", paste(others, collapse = ", "))
run(
  master,
  "IF DB_ID('rehearsal') IS NOT NULL ALTER DATABASE rehearsal SET SINGLE_USER WITH ROLLBACK IMMEDIATE",
  "DROP DATABASE IF EXISTS rehearsal",
  "IF SUSER_ID('rehearsal_reader') IS NOT NULL DROP LOGIN rehearsal_reader",
  # The collation the public texts name; SQL Server 2022's own compatibility level.
  "CREATE DATABASE rehearsal COLLATE Finnish_Swedish_CI_AS",
  "ALTER DATABASE rehearsal SET COMPATIBILITY_LEVEL = 160",
  paste0("CREATE LOGIN rehearsal_reader WITH PASSWORD = '", reader_password, "'")
)
print(DBI::dbGetQuery(master, "SELECT CAST(SERVERPROPERTY('ProductVersion') AS varchar(40)) AS version"))
DBI::dbDisconnect(master)

# Tables live in `base`, which the reader cannot select: it reads views, in `dbo` (the
# stable schema) and in `own` (the steward's), by ownership chaining, and may not read
# their definitions.
db <- connect("rehearsal")
run(
  db, "CREATE SCHEMA base", "CREATE SCHEMA own",
  "CREATE USER rehearsal_reader FOR LOGIN rehearsal_reader",
  "GRANT SELECT ON SCHEMA::dbo TO rehearsal_reader",
  "GRANT SELECT ON SCHEMA::own TO rehearsal_reader"
)
# A base table from "name type" columns, its rows as T-SQL tuples, and a view of it.
object <- function(name, columns, rows, view = paste0("dbo.", name)) {
  run(db, paste0("CREATE TABLE base.[", name, "] (", paste(columns, collapse = ", "), ")"))
  if (length(rows)) {
    run(db, paste0("INSERT INTO base.[", name, "] VALUES ", paste0("(", rows, ")", collapse = ", ")))
  }
  run(db, paste0("CREATE VIEW ", view, " AS SELECT * FROM base.[", name, "]"))
}

long_name <- "an_invented_column_name_beyond_32_characters"
object("Types", c(
  "id int", "pid varchar(12)", "region char(4)", "namn nchar(8)", "t_tiny tinyint",
  "t_small smallint", "t_int int", "t_big bigint", "t_dec decimal(18,0)", "t_num numeric(9,2)",
  "t_float float", "t_real real", "t_bit bit", "t_date date", "t_dt datetime",
  "t_dt2 datetime2(7)", "t_sdt smalldatetime", "t_vc varchar(20)", "t_vcmax varchar(max)",
  "t_nvc nvarchar(20)", "t_quote nvarchar(max)", paste(long_name, "int")
), c(
  paste(
    "1, '000123', '01', N'\u00c5sa', 255, -32768, 2147483620, 9007199254740991,",
    "123456789012345678, 12.50, 1.5, 2.5, 1, '2019-02-28', '2019-01-01T16:33:00.787',",
    "'2019-01-01T00:00:00.1234567', '2019-01-01T10:30:00', '\u00d6berg ',",
    "REPLICATE(CAST('x' AS varchar(max)), 9000), N'\u03a9', N'a,\"b\"', 7"
  ),
  paste0("2", strrep(", NULL", 21)),
  paste0("3, '123', '0180'", strrep(", NULL", 19))
))

# One column per period encoding and storage; rows 2 and 3 are in 2019, 5 is NULL and 6
# unreadable.
periods <- c(
  y_int = "year", y_txt = "year", ym_int = "yyyymm", ym_txt = "yyyymm",
  ymd_int = "yyyymmdd", ymd_txt = "yyyymmdd", ymd_dec = "yyyymmdd", ymd_float = "yyyymmdd",
  d = "date", d_txt = "date", dt = "date"
)
period_row <- function(id, year, month, day, time = "00:00:00") {
  ymd <- paste0(year, month, day)
  iso <- paste(year, month, day, sep = "-")
  paste0(
    id, ", ", year, ", '", year, "', ", year, month, ", '", year, month, "', ", ymd, ", '", ymd,
    "', ", ymd, ", ", ymd, ", '", iso, "', '", iso, "', '", iso, "T", time, "'"
  )
}
object("Periods", c(
  "id int", "y_int int", "y_txt char(4)", "ym_int int", "ym_txt varchar(6)", "ymd_int int",
  "ymd_txt nvarchar(8)", "ymd_dec decimal(8,0)", "ymd_float float", "d date", "d_txt varchar(10)",
  "dt datetime"
), c(
  period_row(1, "2018", "12", "31", "23:59:59.997"),
  period_row(2, "2019", "01", "01"),
  period_row(3, "2019", "12", "31", "23:59:59.997"),
  period_row(4, "2020", "01", "01"),
  paste0("5", strrep(", NULL", 11)),
  "6, NULL, '    ', 201913, '2019', 20190230, 'okand', 20190230, 20190101.5, NULL, '2019-02-30', NULL"
))

# Spells: rows 8 and 9 have no start.
object("Spells", c("id int", "start_ char(8)", "stop_ varchar(8)"), c(
  "1, '20180101', '20181231'", "2, '20180101', '20190101'", "3, '20191231', '20200101'",
  "4, '20200101', '20200201'", "5, '20100101', NULL", "6, '20100101', ''",
  "7, '20100101', 'okand'", "8, NULL, '20190601'", "9, '', '20190601'", "10, '20200101', NULL"
))

# Codes. Row 1's p_wide is exactly 4000 characters and ends in the code looked for.
object("Codes", c(
  "id int", "code varchar(8)", "code_c char(6)", "num int", "fnum float", "p_vc varchar(40)",
  "p_c char(20)", "p_wide nvarchar(4000)", "ar int"
), c(
  "1, 'U09', 'U09', 7, 7, 'U09', 'U09', REPLICATE(N'A', 3996) + N';U09', 2019",
  "2, 'u09', 'u09', -3, 7, 'A01 U09 B02', 'A01;U09', N'A01', 2019",
  "3, 'U099', 'U099', 70, 70, 'U099 A01', 'U099', NULL, NULL",
  "4, 'U_9', 'XU09', 0, 0, 'XU09', 'XU09;A01', N'U099', 2020",
  "5, 'U19', 'U19', NULL, NULL, 'A01 U09', 'A01;B02', NULL, NULL",
  "6, NULL, NULL, 1, 1, NULL, NULL, NULL, 2019",
  "7, NULL, NULL, NULL, NULL, 'A01  B02', 'A01;', NULL, NULL"
))

wide <- paste0("c", 1:1000)
object("Wide", paste(c("id", wide), "int"), paste0("1", strrep(", 1", 1000)))

# A non-ASCII object and column name, in the steward's schema.
object("Bes\u00f6k", c("id int", "k\u00f6n tinyint"), c("1, 1", "2, 2"), "own.[Bes\u00f6k]")
object("Still", "id int", "1", "own.Still") # nothing changes it

# A column extract.R maps to no format, and a lopnr that is no whole number.
object("Odd", c("id int", "t_time time", "bad_key float"), "1, '12:00', 1.5")

# A view whose base column changed after it, without sp_refreshview.
object("Stale", c("id int", "v varchar(10)"), "1, 'a'")
run(db, "ALTER TABLE base.Stale ALTER COLUMN v varchar(50)")

# Base tables, one in each census schema (only dbo's is stable), and the types
# extract.R treats apart: legacy text, money and a date-time with an offset.
run(
  db,
  "CREATE TABLE dbo.Fixed (id int)", "INSERT INTO dbo.Fixed VALUES (1)",
  paste(
    "CREATE TABLE own.Legacy (id int, t_ntext ntext, t_text text, t_money money,",
    "t_smoney smallmoney, t_dto datetimeoffset)"
  ),
  paste(
    "INSERT INTO own.Legacy VALUES (1, REPLICATE(CAST(N'\u00c5' AS nvarchar(max)), 9000),",
    "N'\u00c5sa \u00d6berg', 1234567.8901, -3.25, '2019-01-01T10:30:00+01:00'),",
    "(2, NULL, NULL, NULL, NULL, NULL)"
  )
)

# A resumed order's tables, outside the census. Broken's lopnr stops its first run.
run(
  db, "CREATE SCHEMA extra", "GRANT SELECT ON SCHEMA::extra TO rehearsal_reader",
  "CREATE TABLE extra.Kept (id int)", "INSERT INTO extra.Kept VALUES (1)",
  "CREATE TABLE extra.Grown (id int)", "INSERT INTO extra.Grown VALUES (1)",
  "CREATE TABLE extra.Broken (bad_key float)", "INSERT INTO extra.Broken VALUES (1.5)"
)

# ---- The runners --------------------------------------------------------------------

work <- tempfile("rehearsal-", tmpdir = dirname(tempdir())) # kept after the run
dir.create(file.path(work, "orders"), recursive = TRUE)
entry <- function(schema, table, column, ...) list(schema = schema, table = table, column = column, ...)
config <- list(
  steward = "rehearsal", base = work, fetch_rows = 2L,
  odbc = odbc_args("rehearsal", "rehearsal_reader", reader_password),
  census = list(
    delivery = "r1", schemas = list("dbo", "own"), types = list("VIEW", "BASE TABLE"),
    stable_schemas = list("dbo"),
    keys = list(list(schema = "dbo", table = "Types", columns = list(list(name = "pid", lopnr = TRUE)))),
    periods = c(unname(Map(function(column, encoding) {
      entry("dbo", "Periods", column, encoding = encoding)
    }, names(periods), periods)), list(entry("own", "Legacy", "t_dto", encoding = "date"))),
    lopnr = list(entry("dbo", "Odd", "bad_key")),
    packed = list(
      entry("dbo", "Codes", "p_vc", separator = " "),
      entry("dbo", "Codes", "p_c", separator = ";")
    )
  )
)
config_path <- file.path(work, "extract-config.json")
jsonlite::write_json(config, config_path, auto_unbox = TRUE)
Sys.setenv(REG_EXTRACT_CONFIG = config_path)

# MONA's R runs in code page 1252. The runners run in it; this script does not, as its
# setup sends non-ASCII names as text.
mona_locale <- "sv_SE.CP1252"
stopifnot("generate the sv_SE.CP1252 locale (README.md)" =
  tolower(mona_locale) %in% tolower(system2("locale", "-a", stdout = TRUE)))

# Runs a runner as the data manager does; its console and exit code.
runner <- function(script) {
  log <- file.path(work, paste0(script, ".Rout"))
  status <- system2(
    file.path(R.home("bin"), "Rscript"), shQuote(file.path(runners, script)),
    stdout = log, stderr = log, env = paste0("LC_ALL=", mona_locale)
  )
  out <- iconv(readLines(log, warn = FALSE), "CP1252", "UTF-8")
  cat(out, sep = "\n")
  list(status = status, out = out)
}
# The exact state census.R keeps per object, by "schema.object".
states <- function() {
  read <- lapply(
    list.files(file.path(work, "census", "state"), full.names = TRUE),
    jsonlite::read_json, simplifyVector = TRUE
  )
  stats::setNames(read, vapply(read, function(s) paste0(s$schema, ".", s$object), ""))
}

check("reader sees no view definition", DBI::dbGetQuery(
  do.call(DBI::dbConnect, c(list(odbc::odbc()), config$odbc)),
  "SELECT OBJECT_DEFINITION(OBJECT_ID('dbo.Stale')) AS d"
)$d, NA_character_)

census <- runner("census.R")
check("census exit (the stale view fails)", census$status, 8L)
st <- states()
check("census failed objects", names(Filter(function(s) s$status != "ok", st)), "dbo.Stale")
check("census names the stale view", any(grepl("view metadata stale: v declared varchar(10)", census$out, fixed = TRUE)), TRUE)
years <- st[["dbo.Periods"]]$years
for (column in names(periods)) {
  mine <- years[years$column == column, ]
  mine <- mine[order(mine$year), ]
  # Years as the values read: an int year has no validity test, so rows 5 and 6
  # are NULL; the others read 2018 once, 2019 twice, 2020 once.
  check(paste("census years of", column), as.integer(c(mine$year, mine$count)), c(2018:2020, 1L, 2L, 1L))
}
key <- st[["dbo.Types"]]$keys
check("census key: 000123 and 123 are one, one NULL", as.integer(c(key$duplicate_rows, key$key_nulls)), c(2L, 1L))
tokens <- st[["dbo.Codes"]]$profile
tokens <- tokens[startsWith(tokens$measure, "empty_token:"), ]
check("census empty packed codes", as.integer(tokens$count[order(tokens$column)]), c(1L, 1L))
base_table <- st[["own.Legacy"]]
nulls <- base_table$profile[base_table$profile$measure == "nulls", ]
check(
  "census profiles a base table's legacy types",
  stats::setNames(as.integer(nulls$count), nulls$column)[c("id", "t_ntext", "t_text", "t_money", "t_smoney", "t_dto")],
  c(id = 0L, t_ntext = 1L, t_text = 1L, t_money = 1L, t_smoney = 1L, t_dto = 1L)
)
check("census years of a datetimeoffset", as.integer(c(base_table$years$year, base_table$years$count)), c(2019L, 1L))
odd <- st[["dbo.Odd"]]$profile
check("census: a key that is no whole number", as.integer(odd$count[odd$column == "bad_key" & odd$measure == "not_whole"]), 1L)

# The file that leaves MONA: its header, counts rounded up to the next 10 (a true 0
# stays 0), the failed object and the non-ASCII names.
published <- readLines(file.path(work, "census", "census.csv"), encoding = "UTF-8")
check("census.csv header", grep("^# [a-z0-9_]+=", published, value = TRUE), c(
  "# census_version=1", "# delivery=r1", "# database=rehearsal",
  paste0("# storage_export_sha256=", unname(tools::sha256sum(file.path(work, "census", "storage_export.csv"))))
))
expected <- c(
  "own,Bes\u00f6k,,rows,10", "own,Bes\u00f6k,id,nulls,0", "own,Bes\u00f6k,k\u00f6n,values,10",
  "dbo,Periods,,rows,10", "dbo,Odd,bad_key,not_whole,10", "dbo,Stale,,status:failed:none,"
)
check("census.csv rows", expected[expected %in% published], expected)

# Orders take each column's storage from the census's storage export, as an order made
# from the holdings does.
storage <- utils::read.csv(file.path(work, "census", "storage_export.csv"), encoding = "UTF-8")
column <- function(schema, table, name, ...) {
  at <- storage$table_schema == schema & storage$table_name == table & storage$column_name == name
  s <- storage[at, ]
  stopifnot(nrow(s) == 1L)
  number <- function(x) if (!is.na(x)) as.integer(x)
  list(name = name, role = "ordered", refs = list(), storage = list(
    type = s$data_type, length = number(s$character_maximum_length),
    precision = number(s$numeric_precision), scale = number(s$numeric_scale)
  ), ...)
}
order_entry <- function(name, table, columns, ..., schema = "dbo") {
  cols <- lapply(columns, function(c) if (is.list(c)) c else column(schema, table, c))
  list(name = name, schema = schema, table = table, delivery = NULL, columns = cols, ...)
}
order_file <- function(name, format, ...) {
  jsonlite::write_json(list(
    version = 9L, extract_format = format,
    provenance = list(
      mode = "steward_holdings", steward = "rehearsal", catalog = NULL, holdings = NULL,
      base_generation = NULL, project = NULL
    ),
    files = list(...), clips = list(), findings = list()
  ), file.path(work, "orders", paste0(name, ".json")), auto_unbox = TRUE, null = "null")
}

all_types <- storage$column_name[storage$table_name == "Types"]
types_file <- function(format) {
  columns <- lapply(all_types, function(n) {
    col <- column("dbo", "Types", n)
    if (n == "pid") col$lopnr <- TRUE
    if (n == "t_vc") {
      col$role <- "manual"
      col$declined <- "invented reason"
    }
    if (n == long_name && format == "dta") col$stata_name <- "an_invented_column_name_b_0a1b2c"
    col
  })
  order_entry("types", "Types", columns)
}
for (format in c("parquet", "dta", "csv")) order_file(paste0("types-", format), format, types_file(format))

year_2019 <- list(list(from = "2019-01-01", to = "2019-12-31"))
period_files <- unname(Map(function(column, encoding) {
  filter <- list(column = column, encoding = encoding, ranges = year_2019)
  order_entry(column, "Periods", "id", row_filter = filter)
}, names(periods), periods))
kept <- order_entry("undated", "Periods", "id", row_filter = list(
  column = "ymd_txt", encoding = "yyyymmdd", ranges = year_2019, keep_undated = TRUE
))
do.call(order_file, c(list("periods", "csv"), period_files, list(kept)))

spell <- function(name, ranges, ...) {
  order_entry(name, "Spells", "id", row_filter = list(
    column = "start_", encoding = "yyyymmdd", end_column = "stop_", ranges = ranges, ...
  ))
}
order_file(
  "spells", "csv", spell("closed", year_2019), spell("undated", year_2019, keep_undated = TRUE),
  spell("from", list(list(from = "2019-01-01")))
)

codes <- function(name, col, codes = list(), prefixes = list(), packed = NULL, ...) {
  target <- column("dbo", "Codes", col)
  target$packed <- packed
  order_entry(name, "Codes", list("id", target), code_filter = list(column = col, codes = codes, prefixes = prefixes), ...)
}
order_file(
  "codes", "csv",
  codes("exact", "code", list("U09")),
  codes("prefix", "code", prefixes = list("U_")),
  codes("padded", "code_c", list("U09")),
  codes("int", "num", list("7", "-3")),
  codes("float", "fnum", list("7")),
  codes("packed", "p_vc", list("U09"), packed = " "),
  codes("packed_prefix", "p_vc", prefixes = list("U09"), packed = " "),
  codes("packed_char", "p_c", list("U09"), packed = ";"),
  codes("packed_wide", "p_wide", list("U09"), packed = ";"),
  codes("period_too", "code_c", prefixes = list("U09"), row_filter = list(
    column = "ar", encoding = "year", ranges = year_2019
  ))
)

order_file("wide", "parquet", order_entry("wide", "Wide", c("id", wide)))
order_file("names", "parquet", order_entry("names", "Bes\u00f6k", c("id", "k\u00f6n"), schema = "own"))
order_file("stale", "csv", order_entry("stale", "Stale", c("id", "v")))
order_file("stale-unordered", "csv", order_entry("stale_id", "Stale", "id"))
missing <- column("dbo", "Stale", "id")
missing$name <- "no_such_column"
order_file("missing", "csv", order_entry("missing", "Stale", list(missing)))
drifted <- column("dbo", "Stale", "id")
drifted$storage$type <- "bigint"
order_file("drifted", "csv", order_entry("drifted", "Stale", list(drifted)))
order_file("time", "parquet", order_entry("time", "Odd", "t_time"))
bad <- column("dbo", "Odd", "bad_key")
bad$lopnr <- TRUE
order_file("badkey", "csv", order_entry("badkey", "Odd", list(bad)))

legacy <- function(columns) order_entry("legacy", "Legacy", c("id", columns), schema = "own")
# ntext ahead of other columns: the driver the runners require reads a long column there.
order_file("legacy-csv", "csv", legacy(c("t_ntext", "t_text", "t_money", "t_smoney")))
order_file("legacy-parquet", "parquet", legacy(c("t_ntext", "t_text")))
order_file("legacy-dta", "dta", legacy(c("t_ntext", "t_text")))
order_file("money", "parquet", legacy("t_money"))
order_file("smallmoney", "dta", legacy("t_smoney"))
order_file("offset", "csv", legacy("t_dto"))

# Files are written by name, so c_broken stops the order after the other two.
id <- column("dbo", "Stale", "id")
resumed <- function(name, table, col = id) order_entry(name, table, list(col), schema = "extra")
order_file(
  "resume", "csv", resumed("a_kept", "Kept"), resumed("b_grown", "Grown"),
  resumed("c_broken", "Broken", bad)
)

# ---- What extract.R wrote -----------------------------------------------------------

extract <- runner("extract.R")
# Each order's lines, from its `order <name>` line to the next.
sections <- split(extract$out, cumsum(grepl("^order ", extract$out)))
names(sections) <- vapply(sections, function(s) sub("^order (\\S+).*", "\\1", s[1]), "")
refused <- function(name, code, says) {
  lines <- sections[[name]]
  check(paste("refuses", name, "with", code), any(grepl(paste0("FAILED (exit code ", code, ")"), lines, fixed = TRUE)) &&
    any(grepl(says, lines, fixed = TRUE)), TRUE)
}
refused("stale", 7L, "view metadata stale")
refused("missing", 7L, "has no column no_such_column")
refused("drifted", 7L, "is stored as")
refused("time", 7L, "is SQL type time")
refused("badkey", 8L, "not whole numbers within int64")
refused("money", 7L, "is SQL type money")
refused("smallmoney", 7L, "is SQL type smallmoney")
refused("offset", 7L, "is SQL type datetimeoffset")
refused("resume", 8L, "not whole numbers within int64")
# The exit code of the first order that failed, badkey.
check("extract exit", extract$status, 8L)
check("orders that failed", sort(sub("[.]json$", "", list.files(file.path(work, "orders"), "json$")), method = "radix"),
  c("badkey", "drifted", "missing", "money", "offset", "resume", "smallmoney", "stale", "time"))

# A finished file as text columns, NULL as "" in CSV and NA in Parquet.
written <- function(order, name) {
  folder <- Sys.glob(file.path(work, "export_data", paste0(order, "_*")))
  path <- file.path(folder, name)
  if (length(path) != 1L || !file.exists(path)) {
    return(NULL)
  }
  if (endsWith(name, ".csv")) {
    return(utils::read.csv(path, colClasses = "character", na.strings = character(), encoding = "UTF-8", check.names = FALSE))
  }
  table <- arrow::read_parquet(path, as_data_frame = FALSE)
  as.data.frame(stats::setNames(lapply(table$schema$names, function(n) {
    as.vector(table[[n]]$cast(arrow::utf8()))
  }), table$schema$names), check.names = FALSE)
}
ids <- function(order, name) {
  got <- written(order, paste0(name, ".csv"))
  if (!is.null(got)) sort(as.integer(got$id))
}
for (column in names(periods)) check(paste("2019 rows by", column), ids("periods", column), c(2L, 3L))
check("keep_undated keeps NULL and unreadable periods", ids("periods", "undated"), c(2L, 3L, 5L, 6L))
log <- written("periods", "run_log.csv")
check("rows without a period, per file", list(nrow(log), unique(log$rows_without_period)), list(12L, "2"))
check("spells that overlap 2019", ids("spells", "closed"), c(2L, 3L, 5L, 6L, 7L))
check("spells, keep_undated", ids("spells", "undated"), c(2L, 3L, 5L, 6L, 7L, 8L, 9L))
check("spells from 2019 on", ids("spells", "from"), c(2L, 3L, 4L, 5L, 6L, 7L, 10L))
want <- list(
  exact = 1:2, prefix = 4L, padded = 1:2, int = 1:2, float = 1:2, packed = c(1L, 2L, 5L),
  packed_prefix = c(1L, 2L, 3L, 5L), packed_char = 1:2, packed_wide = 1L, period_too = 1:2
)
for (name in names(want)) check(paste("code filter", name), ids("codes", name), want[[name]])
log <- written("codes", "run_log.csv")
check("code and period filter: rows without a period", log$rows_without_period[log$file == "period_too.csv"], "1")

first_row <- c(
  id = "1", pid = "123", region = "01", namn = "\u00c5sa", t_tiny = "255", t_small = "-32768",
  t_int = "2147483620", t_big = "9007199254740991", t_dec = "123456789012345678",
  t_float = "1.5", t_real = "2.5", t_date = "2019-02-28", t_vc = "\u00d6berg ",
  t_vcmax = strrep("x", 9000), t_nvc = "\u03a9", t_quote = "a,\"b\""
)
values <- function(got) {
  if (!is.null(got)) unlist(got[order(as.integer(got$id))[1], names(first_row)])
}
csv <- written("types-csv", "types.csv")
check("CSV values", values(csv), first_row)
check("CSV numeric, bit and date-times", unlist(csv[csv$id == "1", c("t_num", "t_bit", "t_dt", "t_dt2", "t_sdt")], use.names = FALSE), c(
  "12.50", "1", "2019-01-01 16:33:00.787", "2019-01-01 00:00:00.1234567", "2019-01-01 10:30:00"
))
check("CSV trims char, keeps NULL empty", csv$region[order(as.integer(csv$id))], c("01", "", "0180"))

# Every Types column in Parquet and .dta, by hand from DESIGN.md's "Types per format":
# the Parquet type, then rows 1 to 3 (row 2 is all NULL, row 3 holds pid and region
# only), date-times as microseconds since 1970.
rows <- function(first, third = NA) c(first, NA, third)
types_want <- list(
  id = list("int32", c("1", "2", "3")),
  pid = list("int64", rows("123", "123")),
  region = list("string", rows("01", "0180")),
  namn = list("string", rows("\u00c5sa")),
  t_tiny = list("int32", rows("255")),
  t_small = list("int32", rows("-32768")),
  t_int = list("int32", rows("2147483620")),
  t_big = list("int64", rows("9007199254740991")),
  t_dec = list("decimal128(18, 0)", rows("123456789012345678")),
  t_num = list("decimal128(9, 2)", rows("12.50")),
  t_float = list("double", rows("1.5")),
  t_real = list("float", rows("2.5")),
  t_bit = list("bool", rows("true")),
  t_date = list("date32[day]", rows("2019-02-28")),
  t_dt = list("timestamp[us, tz=UTC]", rows("1546360380787000")),
  t_dt2 = list("timestamp[us, tz=UTC]", rows("1546300800123456")),
  t_sdt = list("timestamp[us, tz=UTC]", rows("1546338600000000")),
  t_vc = list("string", rows("\u00d6berg ")),
  t_vcmax = list("string", rows(strrep("x", 9000))),
  t_nvc = list("string", rows("\u03a9")),
  t_quote = list("string", rows("a,\"b\""))
)
types_want[[long_name]] <- list("int32", rows("7"))

parquet <- arrow::read_parquet(
  Sys.glob(file.path(work, "export_data", "types-parquet_*", "types.parquet")),
  as_data_frame = FALSE
)
check("Parquet columns", parquet$schema$names, names(types_want))
by_id <- order(as.vector(parquet$id))
for (n in names(types_want)) {
  values_of <- parquet[[n]]
  type <- values_of$type$ToString()
  if (startsWith(type, "timestamp")) values_of <- values_of$cast(arrow::int64())
  check(paste("Parquet", n), list(type, as.vector(values_of$cast(arrow::utf8()))[by_id]), types_want[[n]])
}

# The same values as Stata holds them: a decimal beyond 15 digits is text, a NULL string
# "", a boolean 0 or 1, a date-time whole milliseconds.
as_dta <- function(type, v) {
  if (type %in% c("string", "decimal128(18, 0)")) {
    return(ifelse(is.na(v), "", v))
  }
  if (type == "date32[day]") {
    return(v)
  }
  if (startsWith(type, "timestamp")) {
    return(as.numeric(v) %/% 1000)
  }
  if (type == "bool") as.numeric(v == "true") else as.numeric(v)
}
read <- haven::read_dta(Sys.glob(file.path(work, "export_data", "types-dta_*", "types.dta")))
# Sorting drops the Stata format and label, so they are read from `read`.
dta <- read[order(read$id), ]
alias <- "an_invented_column_name_b_0a1b2c"
dta_names <- sub(long_name, alias, names(types_want), fixed = TRUE)
check("dta columns", names(dta), dta_names)
for (i in seq_along(types_want)) {
  v <- dta[[dta_names[i]]]
  got <- if (inherits(v, "POSIXct")) {
    round(as.numeric(v) * 1000)
  } else if (inherits(v, "Date")) {
    as.character(v)
  } else {
    as.vector(v)
  }
  check(paste("dta", dta_names[i]), got, as_dta(types_want[[i]][[1]], types_want[[i]][[2]]))
}
check(
  "dta date and date-time formats",
  vapply(c("t_date", "t_dt", "t_dt2", "t_sdt"), function(n) haven::meta(read[[n]])@format, ""),
  c(t_date = "%td", t_dt = "%tc", t_dt2 = "%tc", t_sdt = "%tc")
)
check("dta alias keeps the full name as its label", attr(read[[alias]], "label"), long_name)

check("manual column named on the console", any(grepl("manual", sections[["types-csv"]]) & grepl("t_vc", sections[["types-csv"]])), TRUE)
check("declined reason on the console", any(grepl(
  "the steward declined to offer this column: invented reason", sections[["types-csv"]],
  fixed = TRUE
)), TRUE)
wide_file <- written("wide", "wide.parquet")
check("wide file columns", length(wide_file), 1001L)
check("wide file rows and values", list(nrow(wide_file), unique(unlist(wide_file, use.names = FALSE))), list(1L, "1"))
names_file <- written("names", "names.parquet")
check("non-ASCII names", names(names_file), c("id", "k\u00f6n"))
check("non-ASCII names' values", list(sort(names_file$id), sort(names_file[["k\u00f6n"]])), list(c("1", "2"), c("1", "2")))
check("a stale column nobody ordered", ids("stale-unordered", "stale_id"), 1L)

legacy_text <- c(strrep("\u00c5", 9000), "\u00c5sa \u00d6berg")
legacy_csv <- written("legacy-csv", "legacy.csv")
legacy_csv <- legacy_csv[order(as.integer(legacy_csv$id)), ]
check("CSV ntext and text", c(legacy_csv$t_ntext[1], legacy_csv$t_text[1]), legacy_text)
check("CSV money and smallmoney", as.numeric(c(legacy_csv$t_money[1], legacy_csv$t_smoney[1])), c(1234567.8901, -3.25))
check("CSV legacy NULLs are empty", unname(unlist(legacy_csv[2, -1])), rep("", 4))
legacy_parquet <- written("legacy-parquet", "legacy.parquet")
legacy_parquet <- legacy_parquet[order(as.integer(legacy_parquet$id)), ]
check("Parquet ntext and text", c(legacy_parquet$t_ntext[1], legacy_parquet$t_text[1]), legacy_text)
legacy_dta <- haven::read_dta(Sys.glob(file.path(work, "export_data", "legacy-dta_*", "legacy.dta")))
legacy_dta <- legacy_dta[order(legacy_dta$id), ]
check("dta ntext and text", c(legacy_dta$t_ntext[1], legacy_dta$t_text[1]), legacy_text)

# ---- A resumed order ----------------------------------------------------------------

unfinished <- file.path(work, "export_data", "resume.partial")
check(
  "a stopped order keeps its finished files", sort(list.files(unfinished), method = "radix"),
  c("a_kept.csv", "b_grown.csv", "order.json", "run_log.csv")
)
written_at <- file.mtime(file.path(unfinished, "a_kept.csv"))
run(db, "UPDATE extra.Broken SET bad_key = 2", "INSERT INTO extra.Grown VALUES (2)")
rerun <- runner("extract.R")
check("resume keeps one file of three", any(grepl("1 of 3 files kept", rerun$out, fixed = TRUE)), TRUE)
check("resume finishes the order", dir.exists(unfinished), FALSE)
done <- Sys.glob(file.path(work, "export_data", "resume_*", "a_kept.csv"))
check("the kept file is not rewritten", file.mtime(done), written_at)
check("a file whose source grew is extracted again", ids("resume", "b_grown"), 1:2)
check("the file that failed is extracted", written("resume", "c_broken.csv")$bad_key, "2")

# ---- A second census ----------------------------------------------------------------

run(db, "INSERT INTO base.[Bes\u00f6k] VALUES (3, 1)")
run(db, "INSERT INTO own.Legacy (id) VALUES (3)", "INSERT INTO dbo.Fixed VALUES (2)")
# SCB's dbo objects never change, so census.R reuses a stable schema's profile without
# counting its rows: a new row there goes unseen.
run(db, paste0("INSERT INTO base.Periods VALUES (7", strrep(", NULL", 11), ")"))
again <- runner("census.R")
check("second census exit", again$status, 8L)
lines_with <- function(word) sort(sub("^\\s+\\S+\\s+(\\S+).*", "\\1", grep(paste0("^\\s+", word), again$out, value = TRUE)))
# A failed rescan prints its reason too, on a FAILED line.
rescanned <- function(object) any(grepl(paste0("^\\s+scanned\\s+", object, "\\s+rows changed"), again$out))
check("a view with new rows is rescanned", rescanned("own\\.Bes\u00f6k"), TRUE)
check("a base table with new rows is rescanned", rescanned("own\\.Legacy"), TRUE)
after <- states()
check("failed objects after the second census", names(Filter(function(s) s$status != "ok", after)), "dbo.Stale")
counted <- c("own.Bes\u00f6k", "own.Legacy", "dbo.Periods", "dbo.Fixed")
check(
  "rows after the second census: rescanned objects counted again, reused dbo ones not",
  unname(vapply(after[counted], function(s) as.integer(s$rows), 0L)),
  c(3L, 3L, 6L, 1L)
)
check(
  "reused: an unchanged own view, and every dbo object that did not fail, new rows or not",
  lines_with("reused"),
  sort(c(paste0("dbo.", c("Codes", "Fixed", "Odd", "Periods", "Spells", "Types", "Wide")), "own.Still"))
)
DBI::dbDisconnect(db)

cat("\n", if (failures) paste(failures, "checks FAILED") else "all checks passed", "; export root: ", work, "\n", sep = "")
quit(save = "no", status = if (failures) 1L else 0L)
