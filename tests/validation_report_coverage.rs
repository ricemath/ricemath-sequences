//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason.

use std::collections::BTreeSet;

/// Documented functions with no reference rows, each with a reason. A name here that is also in
/// the report is an error. A function with an error larger than its tolerance goes here with the
/// words "open fault" and the numbers.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "is_prime_u128",
        "no generated reference rows yet; tests/factor.rs checks it against exact integer code and the task check values",
    ),
    (
        "factor",
        "no generated reference rows yet; tests/factor.rs checks it against exact integer code and the task check values",
    ),
    (
        "factor_u128",
        "no generated reference rows yet; tests/factor.rs checks it against exact integer code and the task check values",
    ),
    (
        "radical",
        "no generated reference rows yet; tests/factor.rs checks it against exact integer code and the task check values",
    ),
    (
        "abc_quality",
        "no generated reference rows yet; tests/factor.rs checks it against exact integer code and the task check values",
    ),
];

fn documented() -> BTreeSet<String> {
    let text = include_str!("../docs/pages/functions.md");
    text.lines()
        .filter_map(|l| l.strip_prefix("### `")?.strip_suffix('`'))
        .map(str::to_string)
        .collect()
}

fn reported() -> BTreeSet<String> {
    let text = include_str!("../docs/validation-report.json");
    text.lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("{\"function\":\"")?;
            Some(rest[..rest.find('"')?].to_string())
        })
        .collect()
}

#[test]
fn given_documented_functions_when_compared_then_each_is_reported_or_listed_with_a_reason() {
    let report = reported();
    let listed: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    for name in documented() {
        assert!(
            report.contains(&name) || listed.contains(name.as_str()),
            "{name} is neither in the report nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn given_not_in_report_when_read_then_each_has_a_reason_and_is_not_reported() {
    let report = reported();
    let docs = documented();
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.trim().is_empty(), "{name}: empty reason");
        assert!(!report.contains(*name), "{name} is in the report too");
        assert!(docs.contains(*name), "{name} is not a documented function");
    }
}

#[test]
fn given_report_when_read_then_it_names_only_documented_functions() {
    let docs = documented();
    for name in reported() {
        assert!(
            docs.contains(&name),
            "{name} is in the report but not documented"
        );
    }
}

#[test]
fn given_the_new_functions_when_report_is_read_then_each_has_an_entry() {
    let report = reported();
    for name in [
        "bernoulli",
        "genocchi",
        "motzkin",
        "schroeder_large",
        "schroeder_small",
        "zigzag",
        "prime_count",
    ] {
        assert!(report.contains(name), "{name} missing from the report");
    }
}

#[test]
fn given_readme_when_read_then_its_entry_and_function_counts_are_true() {
    let text = include_str!("../docs/validation-report.json");
    let entries = text
        .lines()
        .filter(|l| l.starts_with("{\"function\""))
        .count();
    let functions = reported().len();
    let readme = include_str!("../README.md");
    assert!(readme.contains(&format!(
        "records {entries} function and type entries across {functions} functions"
    )));
}
