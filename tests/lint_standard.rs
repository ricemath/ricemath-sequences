//! Given lint exceptions, enforce the fixed standard and its per-file baseline.
mod common;
mod tool_present;

use std::io::Write;
use std::process::{Command, Stdio};
use tool_present::tool_present;

#[cfg(unix)]
fn count(source: &str) -> (usize, String) {
    let driver = r"
import pathlib
import runpy
import sys
import tempfile
checker = runpy.run_path(sys.argv[1])
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    (root / 'sample.rs').write_text(sys.stdin.read(), encoding='utf-8')
    faults, found = checker['counts'](root)
    print(found.get('sample.rs', 0))
    for fault in faults:
        print(fault)
";
    let mut child = Command::new("python3")
        .args(["-I", "-c", driver])
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/lint/check_lints.py"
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
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    let (number, faults) = text.split_once('\n').unwrap();
    (number.parse().unwrap(), faults.to_owned())
}

#[cfg(unix)]
#[test]
fn given_conditional_expect_when_counted_then_each_lint_needs_a_baseline_entry() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = concat!(
        "#[",
        "cfg_attr(test, expect(dead_code, clippy::unwrap_used, reason = \"test\"))]\nfn sample() {}\n"
    );
    assert_eq!(count(source), (2, String::new()));
    let source = concat!(
        "#![",
        "expect(dead_code, reason = \"test\")]\n",
        "#[",
        "expect(clippy::panic, reason = \"test\")]\n"
    );
    assert_eq!(count(source), (2, String::new()));
}

#[cfg(unix)]
#[test]
fn given_forbidden_attributes_when_counted_then_faults_name_the_file() {
    if !tool_present("python3", "--version") {
        return;
    }
    for source in [
        concat!("#[", "allow(dead_code)]\n"),
        concat!("#[", "cfg_attr(test, allow(dead_code))]\n"),
        concat!("#[", "expect(dead_code)]\n"),
        concat!("#[", "cfg_attr(test, expect(dead_code))]\n"),
    ] {
        let (_, faults) = count(source);
        assert!(faults.starts_with("sample.rs:"), "{source}: {faults}");
    }
}

#[test]
fn given_repository_when_lint_self_test_runs_then_clean_and_mutated_copies_are_checked() {
    // The Rust part runs first, so it still runs where python3 is missing.
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u128>(case.arg(0))
    });
    if tool_present("python3", "--version") {
        let output = Command::new("python3")
            .args(["-I", "tools/lint/check_lints.py", "--self-test"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}
