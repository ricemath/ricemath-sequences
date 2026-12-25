//! Given public function documentation, check required sections and useful diagnostics.
mod common;
mod tool_present;

use std::io::Write;
use std::process::{Command, Stdio};
use tool_present::tool_present;

#[cfg(unix)]
fn check(source: &str) -> std::process::Output {
    let driver = r"
import pathlib
import runpy
import sys
checker = runpy.run_path(sys.argv[1])
faults = checker['check_source'](pathlib.Path('src/nested/sample.rs'), sys.stdin.read())
for fault in faults:
    print(fault)
sys.exit(bool(faults))
";
    let mut child = Command::new("python3")
        .args(["-I", "-c", driver])
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/lint/check_fn_docs.py"
        ))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

const DOCS: &str = "/// # Usage\n/// Call this function.\n/// # Examples\n/// Example.\n/// # See also\n/// Related function.\n";

#[cfg(unix)]
#[test]
fn given_missing_sections_when_checked_then_all_are_reported() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = check("pub fn missing() -> Result<(), Error> {}\n");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "src/nested/sample.rs:1: missing # Usage, # Examples, # See also, # Errors\n"
    );
    for section in ["Usage", "Examples", "See also"] {
        let source = DOCS.replace(&format!("/// # {section}\n"), "");
        let output = check(&format!("{source}pub fn incomplete() -> bool {{}}\n"));
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains(&format!("missing # {section}"))
        );
    }
}

#[cfg(unix)]
#[test]
fn given_result_signature_when_multiline_then_errors_are_required() {
    if !tool_present("python3", "--version") {
        return;
    }
    let signature = "#[must_use]\npub fn sample<T>(\n x: T,\n) -> core::result::Result<T, Error>\nwhere T: Copy\n{}\n";
    let output = check(&format!("{DOCS}{signature}"));
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .ends_with("missing # Errors\n")
    );
    let output = check(&format!("{DOCS}/// # Errors\n{signature}"));
    assert!(output.status.success(), "{output:?}");
}

#[cfg(unix)]
#[test]
fn given_headings_in_example_when_checked_then_they_do_not_count() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = "/// # Usage\n/// ```text\n/// # Examples\n/// # See also\n/// # Errors\n/// ```\npub fn sample() -> Result<(), Error> {}\n";
    let output = check(source);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .ends_with("missing # Examples, # See also, # Errors\n")
    );
}

#[test]
fn given_complete_crate_when_checked_then_it_passes() {
    // The Rust part runs first, so it still runs where python3 is missing.
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u128>(case.arg(0))
    });
    if tool_present("python3", "--version") {
        let output = Command::new("python3")
            .args(["-I", "tools/lint/check_fn_docs.py"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

#[cfg(unix)]
#[test]
fn given_nonpublic_items_and_literals_when_checked_then_they_are_ignored() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = r##"
// pub fn comment() -> Result<(), Error> {}
/* pub fn block() {} /* nested */ */
const TEXT: &str = r#"
pub fn raw_string() {}
"#;
const OTHER: &str = "
pub fn string() {}
";
fn private() {}
pub(crate) fn internal() {}
"##;
    let output = check(source);
    assert!(output.status.success(), "{output:?}");
    let output = check(&format!("{DOCS}pub fn sample() -> bool {{}}\n"));
    assert!(output.status.success(), "{output:?}");
    // A private item must break the association with the preceding doc block.
    let output = check(&format!("{DOCS}fn private() {{}}\npub fn missing() {{}}\n"));
    assert_eq!(output.status.code(), Some(1));
}
