//! The README is the crate page: it speaks to Rust users and holds no work-on-the-repository text.

const README: &str = include_str!("../README.md");

fn line_number(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn given_readme_when_read_then_it_starts_with_the_crate_name_and_a_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-sequences"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|l| l.starts_with("This crate calculates"))
    );
}

#[test]
fn given_readme_when_read_then_install_comes_before_example_and_citations() {
    let install = line_number("## Install");
    let example = line_number("## Example");
    let citations = line_number("## Citations and licence");
    assert!(install.is_some() && install < example && example < citations);
    assert!(README.contains("cargo add ricemath-sequences"));
    if let Some(other) = line_number("## Other languages") {
        assert!(example.is_some_and(|line| line < other));
    }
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
fn given_language_folders_when_readme_read_then_each_has_a_header_status_and_link() {
    let section = README
        .split_once("\n## Other languages\n")
        .map(|(_, rest)| rest);
    let section = section.and_then(|rest| rest.split("\n## ").next());
    let mut parts = section.unwrap_or_default().split("\n### ").skip(1);
    for (header, document) in [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ] {
        let part = parts.next().unwrap_or_default();
        assert_eq!(part.lines().next(), Some(header));
        assert!(
            part.contains("Status: complete, not yet published.")
                || part.contains("Status: partial."),
            "{header}: no status"
        );
        assert!(
            part.contains(&format!("See [{document}]({document}).")),
            "{header}: no link"
        );
    }
    assert_eq!(parts.next(), None);
}
