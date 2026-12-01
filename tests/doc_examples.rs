//! README examples and documentation acceptance checks.
mod common;

#[test]
fn given_readme_when_scanned_then_sections_and_root_functions_are_present() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## What you can compute",
        "## Install",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Citations",
    ] {
        let (_, rest) = remaining.split_once(heading).unwrap();
        remaining = rest;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if declaration.starts_with("error::") || declaration.starts_with("uint::") {
            continue;
        }
        let names = declaration.split_once("::{").map_or_else(
            || declaration.rsplit("::").next().unwrap(),
            |(_, names)| names.trim_end_matches('}'),
        );
        for name in names.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
        }
    }
    assert!(readme.contains("dimensionless"));
    assert!(readme.contains("read: none"));
}

#[test]
fn documentation_examples_replay_the_definition() {
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u64>(case.arg(0))
    });
}
