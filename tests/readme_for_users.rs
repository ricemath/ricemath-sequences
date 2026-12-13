//! The README is the crate page: it speaks to Rust users and holds no work-on-the-repository text.
mod common;

const README: &str = include_str!("../README.md");

fn line_number(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn given_readme_when_read_then_it_starts_with_the_crate_name_the_languages_line_and_a_description()
{
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-sequences"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|l| l.starts_with("**Languages:**"))
    );
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|l| l.starts_with("This library works with whole numbers"))
    );
}

#[test]
fn given_readme_when_read_then_the_sections_come_in_the_planned_order() {
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let line = line_number(heading).unwrap_or_else(|| panic!("no {heading}"));
        assert!(line > previous, "{heading} is out of order");
        previous = line;
    }
    assert!(README.contains("cargo add ricemath-sequences"));
    assert_eq!(line_number("## Other languages"), None);
}

#[test]
fn given_readme_when_searched_then_it_has_no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README has {text:?}");
    }
}

#[test]
fn given_readme_when_read_then_it_has_release_dates_and_the_footer() {
    assert!(README.contains("### 0.1.1 (2026-12-08)"));
    assert!(README.contains("### 0.1.0 (2026-12-08)"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn given_other_languages_when_readme_read_then_each_release_fact_is_stated() {
    for text in [
        "`pyrmathsequences`, release 0.1.1 (2026-12-11)",
        "`@ricemath/sequences`, release 0.1.1 (2026-12-12)",
        "Go: not released yet, so `go get` does not work yet",
        "in no package registry",
    ] {
        assert!(README.contains(text), "README lacks {text:?}");
    }
    assert!(!README.contains("not yet published"));
}

#[test]
fn given_quick_start_when_copied_then_both_examples_are_complete_programs() {
    let quick = README
        .split_once("## Quick start")
        .unwrap()
        .1
        .split_once("## Functions")
        .unwrap()
        .0;
    for block in quick.split("```rust\n").skip(1).take(2) {
        let body = block.split_once("```").unwrap().0;
        assert!(body.contains("fn main()"), "not a complete program: {body}");
        assert!(body.contains("println!"), "program does not print: {body}");
    }
}

#[test]
fn given_function_sections_when_read_then_each_has_the_required_details() {
    let reference = include_str!("../docs/pages/functions.md");
    let mut count = 0;
    for section in README.split("\n### `").skip(1) {
        let (name, section) = section.split_once("`\n").unwrap();
        let section = section.split("\n## ").next().unwrap();
        assert!(README.contains(&format!("[`{name}`](#{name})")));
        let plain = reference
            .split_once(&format!("### `{name}`\n"))
            .unwrap()
            .1
            .lines()
            .find(|line| line.starts_with("**In plain words:**"))
            .unwrap();
        assert!(
            section.lines().any(|line| line == plain),
            "plain words: {name}"
        );
        let mut rest = section;
        for label in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            rest = rest
                .split_once(label)
                .unwrap_or_else(|| panic!("{name}: {label}"))
                .1;
        }
        assert!(
            section.contains("| Name | Type | Unit | Meaning | Limits |"),
            "{name}"
        );
        assert!(section.contains(&format!("pub fn {name}")), "{name}");
        assert!(!section.contains("| `?` |"), "missing input type: {name}");
        assert!(
            section.contains("```text\n"),
            "missing printed result: {name}"
        );
        count += 1;
    }
    assert_eq!(count, 38);
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u64>(case.arg(0))
    });
}
