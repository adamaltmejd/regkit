//! Our own table file (`reg_export_gate/schemas/aggregates.schema.json`), the
//! only one the gates read, by its bytes (`reg_export_gate/DESIGN.md`, "Table
//! file"). The gates do not check its shape, so these tests do: what a column
//! names fits, and every published figure has the rules it must have.

use std::collections::HashSet;

use reg_export_gate::{Column, ColumnType, File, Role, STOCK, Schema};

fn shipped() -> Schema {
    let (_, bytes) = STOCK
        .iter()
        .find(|(name, _)| name.ends_with(".schema.json"))
        .expect("a stock table file");
    serde_json::from_slice(bytes).expect("the shipped table file parses")
}

/// A rule on a published figure, with what it reads.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    /// Floored on the truth its `support` names.
    Support,
    /// Floored on a second unit's truth too, in a file with a `unit`.
    UnitSupport,
    /// A floor of its own.
    Minimum(i32),
    /// Suppressed on 1 or 2 non-zero contributors.
    Contributors,
    /// Flagged where its largest units hold too much of its total.
    Dominance,
    /// Rests on the row's support cells.
    SupportCells,
    /// Suppressed on too few residual degrees of freedom, read from `rank`'s
    /// parameters and the `n_obs` count.
    DegreesOfFreedom,
    /// `rank`: names the parameters the two model rules read.
    Parameters,
    /// Suppressed on an intercept-only fit.
    InterceptOnly,
    /// Supplied inference, gone on a clustered model.
    ClusteredInference,
    /// Suppressed on a low-rank fit.
    FewParameters,
    /// A count floored on its persons too.
    Persons,
    /// The cluster count: published only well below the published persons.
    Clusters,
    /// A public unit's count, exact, floored on the row's persons.
    ExactUnits,
}

use Rule::{
    ClusteredInference, Clusters, Contributors, DegreesOfFreedom, Dominance, ExactUnits,
    FewParameters, InterceptOnly, Minimum, Parameters, Persons, Support, SupportCells, UnitSupport,
};

/// Every statistic and count of the shipped file, by file and column, with the
/// rules it must have; empty means none beyond the floor (and, for a count, the
/// noise), with the reason beside it. Written from the design note, never from
/// the table file: a new column takes a line here, and its reviewer reads that
/// line first.
const RULES: &[(&str, &str, &[Rule])] = &[
    // The ordinary count of persons.
    ("counts.parquet", "n_persons", &[]),
    ("counts.parquet", "n_units", &[Persons, ExactUnits]),
    ("statistics.parquet", "n_persons", &[]),
    ("statistics.parquet", "n_units", &[Persons, ExactUnits]),
    (
        "statistics.parquet",
        "value",
        &[Support, UnitSupport, Contributors, Dominance],
    ),
    ("quantiles.parquet", "n_persons", &[]),
    ("quantiles.parquet", "n_units", &[Persons, ExactUnits]),
    (
        "quantiles.parquet",
        "p10",
        &[Support, UnitSupport, Minimum(100)],
    ),
    (
        "quantiles.parquet",
        "p25",
        &[Support, UnitSupport, Minimum(40)],
    ),
    (
        "quantiles.parquet",
        "p50",
        &[Support, UnitSupport, Minimum(20)],
    ),
    (
        "quantiles.parquet",
        "p75",
        &[Support, UnitSupport, Minimum(40)],
    ),
    (
        "quantiles.parquet",
        "p90",
        &[Support, UnitSupport, Minimum(100)],
    ),
    ("coefficients.parquet", "n_persons", &[]),
    ("coefficients.parquet", "n_obs", &[Persons]),
    ("coefficients.parquet", "rank", &[Support, Parameters]),
    (
        "coefficients.parquet",
        "clusters",
        &[Persons, Clusters, DegreesOfFreedom],
    ),
    (
        "coefficients.parquet",
        "estimate",
        &[
            Support,
            SupportCells,
            DegreesOfFreedom,
            Contributors,
            Dominance,
        ],
    ),
    (
        "coefficients.parquet",
        "std_error",
        &[Support, SupportCells, DegreesOfFreedom, InterceptOnly],
    ),
    (
        "coefficients.parquet",
        "p_value",
        &[
            Support,
            SupportCells,
            DegreesOfFreedom,
            InterceptOnly,
            ClusteredInference,
        ],
    ),
    (
        "coefficients.parquet",
        "ci_lower",
        &[
            Support,
            SupportCells,
            DegreesOfFreedom,
            InterceptOnly,
            ClusteredInference,
        ],
    ),
    (
        "coefficients.parquet",
        "ci_upper",
        &[
            Support,
            SupportCells,
            DegreesOfFreedom,
            InterceptOnly,
            ClusteredInference,
        ],
    ),
    (
        "coefficients.parquet",
        "first_stage_f",
        &[Support, SupportCells, DegreesOfFreedom, InterceptOnly],
    ),
    ("models.parquet", "n_persons", &[]),
    ("models.parquet", "n_obs", &[Persons]),
    ("models.parquet", "rank", &[Support, Parameters]),
    (
        "models.parquet",
        "clusters",
        &[Persons, Clusters, DegreesOfFreedom],
    ),
    (
        "models.parquet",
        "r_squared",
        &[
            Support,
            SupportCells,
            DegreesOfFreedom,
            InterceptOnly,
            FewParameters,
        ],
    ),
    (
        "models.parquet",
        "wald_chi2",
        &[Support, SupportCells, DegreesOfFreedom, InterceptOnly],
    ),
    // Fixed by the specification; only checked to be at least 1.
    ("models.parquet", "restrictions", &[Support]),
    // An estimator setting, not a figure about people.
    ("design.parquet", "value", &[Support]),
    ("support.parquet", "n_persons", &[]),
];

fn check_only(file: &File, name: &str, ty: ColumnType) -> bool {
    file.column(name)
        .is_some_and(|c| c.role == Role::CheckOnly && c.ty == ty)
}

fn count<'a>(file: &'a File, name: &str) -> Option<&'a Column> {
    file.column(name).filter(|c| c.role.is_count())
}

/// Every model statistic but the estimate (`model::INFERENCE_CLASS`).
const INFERENCE_CLASS: [&str; 7] = [
    "std_error",
    "p_value",
    "ci_lower",
    "ci_upper",
    "first_stage_f",
    "r_squared",
    "wald_chi2",
];

/// The rules `col` calls for: by its role, by each field it has, and by the name
/// a rule finds it by, whether or not the file has what that rule reads.
fn called_for(file: &File, col: &Column) -> Vec<Rule> {
    let name = col.name.as_str();
    let is_count = col.role.is_count();
    let fields = [
        // Every statistic rests on a truth: the gate reads its `support`.
        (col.role == Role::Statistic, Support),
        (col.unit_support.is_some(), UnitSupport),
        (col.nonzero.is_some(), Contributors),
        (col.dominance.is_some(), Dominance),
        // A magnitude's contributors are counted beside its shares.
        (col.dominance.is_some(), Contributors),
        (col.cells == Some(true), SupportCells),
        (name == "rank" && col.parameters.is_some(), Parameters),
        (col.persons.is_some(), Persons),
    ];
    let inference = INFERENCE_CLASS.contains(&name);
    let names = [
        (inference, InterceptOnly),
        (
            inference || name == "estimate" || name == "clusters",
            DegreesOfFreedom,
        ),
        (
            ["p_value", "ci_lower", "ci_upper"].contains(&name),
            ClusteredInference,
        ),
        (name == "r_squared", FewParameters),
        (name == "clusters", Clusters),
        (name == "n_units", ExactUnits),
        // A figure on a row with a unit rests on the unit too.
        (!is_count && file.column("unit").is_some(), UnitSupport),
    ];
    let mut rules: Vec<Rule> = col.min_support.map(Minimum).into_iter().collect();
    for (holds, rule) in fields.into_iter().chain(names) {
        if holds && !rules.contains(&rule) {
            rules.push(rule);
        }
    }
    rules
}

/// Whether the file holds what `rule` reads for `col`: without it the rule
/// would silently not run.
fn runs(file: &File, col: &Column, rule: Rule) -> bool {
    let named = |name: &Option<String>| {
        name.as_deref()
            .is_some_and(|n| check_only(file, n, ColumnType::Integer))
    };
    let degrees = || {
        count(file, "n_obs").is_some()
            && file
                .column("rank")
                .is_some_and(|c| c.role == Role::Statistic && named(&c.parameters))
    };
    let double = col.role == Role::Statistic && col.ty == ColumnType::Double;
    match rule {
        Support => named(&col.support),
        UnitSupport => named(&col.unit_support),
        Minimum(floor) => floor >= 1 && col.min_support == Some(floor),
        Contributors => named(&col.nonzero),
        Dominance => col.dominance.as_ref().is_some_and(|shares| {
            shares.len() == 2
                && shares[0] != shares[1]
                && shares
                    .iter()
                    .all(|s| check_only(file, s, ColumnType::Double))
        }),
        SupportCells => col.cells == Some(true) && file.cells.is_some(),
        DegreesOfFreedom => degrees() && (double || col.role.is_count()),
        Parameters => degrees() && col.ty == ColumnType::Integer,
        InterceptOnly => {
            degrees()
                && double
                // A test across models names the fewest parameters it rests on.
                && (col.name != "wald_chi2" || col.parameters.as_deref() == Some("fit_params_true"))
                && (col.name != "wald_chi2" || named(&col.parameters))
        }
        ClusteredInference => {
            double
                && count(file, "clusters").is_some()
                && file
                    .column("inference")
                    .is_some_and(|c| c.role == Role::Dimension && c.ty == ColumnType::String)
        }
        FewParameters => {
            double
                && file
                    .column("rank")
                    .is_some_and(|c| c.role == Role::Statistic && c.ty == ColumnType::Integer)
        }
        Persons => col.role.is_count() && named(&col.persons),
        Clusters => {
            col.role.is_count()
                && file
                    .columns
                    .iter()
                    .any(|c| c.role.is_count() && c.units == col.persons)
        }
        // The truth of a public unit's count is read by its own `units` and by
        // `unit_support` only: anything else would read it as persons.
        ExactUnits => {
            col.role == Role::Count
                && file
                    .column("unit")
                    .is_some_and(|c| c.role == Role::Dimension && c.ty == ColumnType::String)
                && count(file, "n_persons").is_some_and(|c| c.units == col.persons)
                && col.units.as_deref().is_some_and(|truth| {
                    let by_unit = file
                        .columns
                        .iter()
                        .filter(|c| c.unit_support.as_deref() == Some(truth))
                        .count();
                    naming(file, truth) == by_unit + 1
                })
        }
    }
}

#[test]
fn every_figure_has_its_rules() {
    let schema = shipped();
    let mut listed = HashSet::new();
    for &(file_name, column, rules) in RULES {
        let what = format!("{file_name} {column}");
        assert!(listed.insert((file_name, column)), "{what}: listed twice");
        let file = schema.files.iter().find(|f| f.name == file_name);
        let file = file.unwrap_or_else(|| panic!("{what}: no such file"));
        let col = file.column(column);
        let col = col.unwrap_or_else(|| panic!("{what}: no such column"));
        assert!(
            col.role == Role::Statistic || col.role.is_count(),
            "{what}: not a statistic or a count"
        );
        for &rule in rules {
            assert!(
                runs(file, col, rule),
                "{what}: the file lacks what {rule:?} reads"
            );
        }
        for rule in called_for(file, col) {
            assert!(
                rules.contains(&rule),
                "{what}: calls for {rule:?}, not listed"
            );
        }
    }
    for file in &schema.files {
        for col in &file.columns {
            if col.role == Role::Statistic || col.role.is_count() {
                assert!(
                    listed.contains(&(file.name.as_str(), col.name.as_str())),
                    "{} {}: no line",
                    file.name,
                    col.name
                );
            }
        }
    }
}

/// How many fields of `file` name the column `name`: a support (resolved
/// through the count it names to that count's truth), a truth, a key, a
/// parameter count, a non-zero count, a dominance share, or the cells' `within`.
fn naming(file: &File, name: &str) -> usize {
    let support = |s: &str| {
        file.column(s)
            .and_then(|c| c.units.as_deref())
            .unwrap_or(s)
            .to_owned()
    };
    let fields = file.columns.iter().flat_map(|c| {
        [
            &c.unit_support,
            &c.units,
            &c.persons,
            &c.cell_key,
            &c.parameters,
            &c.nonzero,
        ]
        .into_iter()
        .flatten()
        .cloned()
        .chain(c.support.as_deref().map(support))
        .chain(c.dominance.iter().flatten().cloned())
    });
    fields
        .chain(file.cells.as_ref().map(|c| c.within.clone()))
        .filter(|f| f == name)
        .count()
}

/// A field only a column of its role holds, where the rules look for it.
fn fields_fit_the_role(col: &Column, what: &str) {
    let statistic = [
        col.support.is_some(),
        col.unit_support.is_some(),
        col.min_support.is_some(),
        col.parameters.is_some(),
        col.cells.is_some(),
        col.dominance.is_some(),
        col.nonzero.is_some(),
    ];
    assert!(
        col.role == Role::Statistic || !statistic.contains(&true),
        "{what}: a statistic's field"
    );
    let count = [
        col.units.is_some(),
        col.cell_key.is_some(),
        col.persons.is_some(),
    ];
    assert!(
        col.role.is_count() || !count.contains(&true),
        "{what}: a count's field"
    );
    let dimension = col.role == Role::Dimension;
    assert!(
        col.values.is_none() || dimension && col.ty == ColumnType::String,
        "{what}: `values`"
    );
    assert!(col.required.is_none() || dimension, "{what}: `required`");
    assert!(
        col.parameters.is_none() || col.name == "rank" || col.name == "wald_chi2",
        "{what}: parameters no rule reads"
    );
}

/// One column, one role: each truth a rule reads as one thing only (`rank`'s
/// parameters, `wald_chi2`'s fit parameters, the `n_obs` rows, the clusters) is
/// a column no other field names, so a rule cannot read the wrong figure; a
/// non-zero count is one only `nonzero` fields name. Every check-only column is
/// exactly one of a truth, a key and a share, so some rule reads it.
#[test]
fn every_column_has_one_role() {
    let schema = shipped();
    let mut files = HashSet::new();
    for file in &schema.files {
        let at = &file.name;
        assert!(files.insert(at), "{at}: two files");
        assert!(at.ends_with(".parquet"), "{at}: not a data file name");
        let mut names = HashSet::new();
        for col in &file.columns {
            assert!(names.insert(&col.name), "{at} {}: two columns", col.name);
        }
        let flags = file.columns.iter().filter(|c| c.role == Role::ReviewFlag);
        assert!(flags.count() <= 1, "{at}: two review flags");
        for name in ["n_obs", "clusters"] {
            if let Some(truth) = file.column(name).and_then(|c| c.units.as_deref()) {
                assert_eq!(naming(file, truth), 1, "{at} {truth}: shared");
            }
        }
        for name in ["rank", "wald_chi2"] {
            if let Some(truth) = file.column(name).and_then(|c| c.parameters.as_deref()) {
                assert_eq!(naming(file, truth), 1, "{at} {truth}: shared");
            }
        }
        for truth in file.columns.iter().filter_map(|c| c.nonzero.as_deref()) {
            let by_nonzero = file
                .columns
                .iter()
                .filter(|c| c.nonzero.as_deref() == Some(truth));
            assert_eq!(
                naming(file, truth),
                by_nonzero.count(),
                "{at} {truth}: shared"
            );
        }
        for col in &file.columns {
            let what = format!("{at} {}", col.name);
            fields_fit_the_role(col, &what);
            match col.role {
                Role::Count | Role::PersonCount => {
                    assert_eq!(col.ty, ColumnType::Integer, "{what}: a count's type");
                    // The gate writes every count from its truth and cell key.
                    for truth in [&col.units, &col.cell_key] {
                        let truth = truth.as_deref().unwrap_or_default();
                        assert!(
                            check_only(file, truth, ColumnType::Integer),
                            "{what}: a count without its truth and cell key"
                        );
                    }
                    assert_ne!(col.units, col.cell_key, "{what}: the truth as the key");
                }
                Role::CheckOnly => {
                    let fields = |pick: fn(&Column) -> Vec<&Option<String>>| {
                        file.columns
                            .iter()
                            .flat_map(pick)
                            .any(|f| f.as_deref() == Some(&col.name))
                    };
                    let truth = fields(|c| {
                        vec![
                            &c.support,
                            &c.unit_support,
                            &c.units,
                            &c.persons,
                            &c.parameters,
                            &c.nonzero,
                        ]
                    }) || file.cells.as_ref().is_some_and(|c| c.within == col.name);
                    let key = fields(|c| vec![&c.cell_key]);
                    let share = file
                        .columns
                        .iter()
                        .flat_map(|c| c.dominance.iter().flatten())
                        .any(|s| *s == col.name);
                    let uses = [truth, key, share].iter().filter(|u| **u).count();
                    assert_eq!(uses, 1, "{what}: not one of a truth, a key and a share");
                    let ty = if share {
                        ColumnType::Double
                    } else {
                        ColumnType::Integer
                    };
                    assert_eq!(col.ty, ty, "{what}: its type");
                }
                Role::ReviewFlag => assert_eq!(col.ty, ColumnType::String, "{what}: its type"),
                // A dimension is published as staged, under no rule: no figure
                // and no name a rule finds a figure by.
                Role::Dimension => {
                    assert_ne!(col.ty, ColumnType::Double, "{what}: a figure");
                    assert!(
                        !INFERENCE_CLASS.contains(&col.name.as_str()) && col.name != "clusters",
                        "{what}: a figure's name"
                    );
                }
                Role::Statistic => {}
            }
        }
    }
}

/// A file's support cells are another file of the table file, without cells of
/// its own, with a `cell` name, one count, whose truth is the cell's, and no key
/// that differs from the naming file's; `within` is a check-only truth there.
#[test]
fn support_cells_fit_their_files() {
    let schema = shipped();
    for file in &schema.files {
        let Some(cells) = &file.cells else {
            continue;
        };
        let at = &file.name;
        assert!(
            check_only(file, &cells.within, ColumnType::Integer),
            "{at}: `within`"
        );
        let support = schema.files.iter().find(|f| f.name == cells.file);
        let support = support.unwrap_or_else(|| panic!("{at}: no support file"));
        assert!(
            support.name != file.name && support.cells.is_none(),
            "{at}: its cells name cells"
        );
        let counts = support.columns.iter().filter(|c| c.role.is_count());
        assert_eq!(counts.count(), 1, "{at}: the support file's counts");
        assert!(
            support
                .column("cell")
                .is_some_and(|c| { c.role == Role::Dimension && c.ty == ColumnType::String }),
            "{at}: no cell name"
        );
        for key in &support.columns {
            if key.role != Role::Dimension || key.name == "cell" {
                continue;
            }
            assert!(
                file.column(&key.name)
                    .is_none_or(|c| c.role == Role::Dimension && c.ty == key.ty),
                "{at} {}: not the key the cells match on",
                key.name
            );
        }
    }
}

/// `statistic` is a closed list: a row is a mean or a standard deviation, never
/// an extreme, a total or a quantile.
#[test]
fn a_statistic_is_a_mean_or_a_standard_deviation() {
    let schema = shipped();
    let file = schema.files.iter().find(|f| f.name == "statistics.parquet");
    let statistic = file.and_then(|f| f.column("statistic"));
    let statistic = statistic.expect("statistics.parquet has `statistic`");
    assert_eq!(
        statistic.values.as_deref(),
        Some(&["mean".to_owned(), "sd".to_owned()][..])
    );
    assert_eq!(statistic.required, Some(true));
}
