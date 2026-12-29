# Reviewing an export on MONA

For the researcher, on MONA, after a run that passed the export gate and before anything is
sent out. The gate has checked every table. This review covers what a program cannot judge.
If something looks wrong, do not send the export: tell the agent which table and which check,
never a value, so that the code can be changed and run again.

For a package from `describe_data.R`, read `output\describe\` for `output\` below and that
script's own log for `run.Rout`. Every row is new.

## 1. Is it the right run?

Look at the last lines of `run.Rout`.

- **`SOURCE ID`** is the same as the one the agent gave you. If not, the files on MONA are not
  the ones the agent tested: upload them again.
- **`TARGETS WITH WARNINGS`** names the steps that gave warnings. Tell the agent the names,
  never the text of a warning. It finds the cause before the figures are used.
- **`BASELINE`** names the export this one is compared with, by its source id and time. It
  should be the last one you sent out. If you did not send that one, read every row. `none`
  or `review everything` means the same: every row counts as new.
- **`KEY EPOCH CHANGED`** or **`KEY EPOCH OF THE BASELINE UNKNOWN`**: every count has new
  random noise. Someone who has both this export and an earlier one can compare them and come
  closer to the true counts. If you did not ask for new keys, find out why before you send it.
- **`REVIEW COPIES NOT WRITTEN`**: there is nothing in `output\review\`. Read the tables in
  `output\export\` whole.
- **`NOT ARCHIVED`**: this export is fine, but the next run cannot be compared with it, so you
  will have to read everything then.

## 2. What to read

Start with `output\review\_changes.csv`. It has a line per file and per table: new, changed,
removed or unchanged, with the number of rows of each kind and of flagged rows. A name under
`dropped_columns` is a column left out of the copies because it is empty.

1. `<file>.csv` has the new and changed rows. Read all of them. Beside a changed value stands
   the value you sent out before, in `<column>.approved`.
2. `<file>.removed.csv` has the rows that are gone since then.
3. `unchanged\<file>.csv` has the rows that are the same as before. Read the flagged ones: a
   flag can be new although the values are not.

`review.flags` says why a row needs a closer look ("Flags" below). `review.suppressed` lists
the figures the gate has removed.

"Unchanged" means equal to what you already sent out. It has not been approved again. A
changed figure beside its earlier value can show something about the few persons who made the
difference.

## 3. What to check

- [ ] **Names and ids.** Read the text columns for ids and names of persons. In a package from
  `describe_data.R` they hold the delivery's file and column names.
- [ ] **The exact size of a group.** Look for figures from which it can be worked out, above
  all across several exports and in tables with a Total row beside all the groups' means. For
  one group, never a standard deviation beside the standard error of its mean, the mean of
  a square or a logarithm beside the mean and standard deviation, two kinds of standard
  deviation, or the R² of a model of group dummies beside the groups' means and standard
  deviations.
- [ ] **A total less its groups.** Where one group is removed or left out beside a Total row
  and the other groups, subtraction gives it back, roughly where the counts have noise.
- [ ] **One person's value.** There should be no minimum, maximum, median or other percentile
  outside `quantiles.parquet`.
- [ ] **A share or a count given as a statistic.** Look at the values in `statistics.parquet`
  (`variable` says what each is). A small share gives the number of persons back. The flag
  `small_share` finds only shares between 0 and 1, not percentages.
- [ ] **A weighted percentile.** Where a few persons carry much of the weight, it can be one
  person's value.
- [ ] **A group's mean in a regression.** An intercept, a difference beside the control
  group's mean, or a term of a model without an intercept can give the mean of a group in
  which only 1 or 2 persons have a value other than 0. The gate would have removed that mean.
  Check the group.
- [ ] **Means of variables that can be negative** (income after losses, a change). The gate
  cannot flag that one person dominates them. Read those of small groups yourself.
- [ ] **The groups behind a regression term.** `support.parquet` lists the groups each term
  compares, with their sizes. The code names them, and the gate cannot tell that one is
  missing. Ask the agent which persons each term rests on, and check that the smallest group
  the estimate compares is among them.
- [ ] **A household's, family's, workplace's or school's value.** Everyone in such a group
  shares it, so its mean needs the number of groups beside the number of persons (`unit` and
  `n_units`). Where `unit` is empty or the column is not there, only persons were counted: have
  the code changed. A package from `describe_data.R` never has it: there, have the figures of
  that variable's source left out.
- [ ] **One small group in many tables.** Each table that shows it with other neighbours
  gives a difference, and the average of many comes close to the group's true figure.
- [ ] **Every flagged row**, by the list below.

## Flags

Set by the gate:

- **`dominance`**: one unit has at least half of the total, or two have at least 70%. Another
  one in the group can then estimate the largest one's value.
  - Figures about firms or other organisations: do not approve. Have the group merged with
    another or the figure left empty, and run again.
  - Figures about persons: look closer. Approve only if someone who knows the group could not
    tell who the largest person is. Have small or local groups and sensitive outcomes merged.
- **`all_zero`**: everyone in the group has 0. Is that true by definition (a benefit they are
  too young to receive, say), or does it reveal something about them? If it reveals something,
  do not approve. Have the group merged with a larger one, and run again.
- **`nonzero_without_contributors`**: the figure is not 0 although everyone in the group has 0.
  Check that a missing value was not filled with 0. If the figure is a difference from a mean
  on purpose, ask the same as for `all_zero`.
- **`small_share`**: a mean between 0 and 1 that reads as a share of fewer than 10 persons.
- **`id_like_labels`**: a table with many rows, nearly all of whose counts are removed. Read the
  labels: they may be ids.
- **`balanced_panel`**: a count of rows (person-years, say) from which the exact number of
  persons can be worked out by division. You decide whether that number may be known.
- **`cell_key_zero`**: a count was removed because its key was 0. Tell the agent. On many rows it
  is an error in the code. On one it can, very rarely, be chance.

Set by the project's code, for a row to check with extra care:

- **`small_group`**: a group just above 10 persons, or a weighted figure that rests on few.
- **`nested_sample`**: one of several samples that differ by a few persons. The difference
  between two of them can show those persons.
- **`sensitive_outcome`**: health, crime, ethnicity and the like.
- **`few_clusters`**: few clusters, so each one weighs much. Check what a cluster is.
- **`discrete_outcome`**: a figure on an outcome with few values, in a group of fewer than a few
  hundred persons. The exact counts can sometimes be worked out from it.
- **`dominance`**: one unit may dominate a variable that can be negative. Judge it as above.

## 4. Send it out

1. Check the size of `output\export\`, `receipt.json` included, against MONA's limit of 50 MB
   a month.
2. Zip `output\export\` and send it out through MONA's own export. Nothing else leaves: not
   `output\review\`, `run.Rout`, `.diagnostics\` or `.regkit\`.
3. Tell the agent when you have approved the files for it to read. Until then, keep the zip
   and anything unpacked from it outside the project folder: the agent reads what is there.
   It then checks the files and records them, so that the next review shows only what has
   changed since.

Leave `.regkit\exports\` where it is. It holds a copy of each export that passed, and the next
run is compared with the copy of the last one you sent out.
