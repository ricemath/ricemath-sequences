//! Missing gate prerequisites fail together before a build starts.
mod common;

use std::path::Path;
use std::process::{Command, Output};

fn preflight(arguments: &str) -> Option<Output> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("tools/gate.sh");
    if !path.is_file() {
        assert!(
            !root.join(".git").exists(),
            "the checkout needs tools/gate.sh"
        );
        return None;
    }
    let source = std::fs::read_to_string(path).expect("read gate at run time");
    let (_, body) = source
        .split_once("require_tools() {")
        .expect("preflight function");
    let (body, _) = body
        .split_once("\nrequire_tool() {")
        .expect("end of preflight");
    let script = format!("set -eu\nrequire_tools() {{{body}\nrequire_tools {arguments}\n");
    Some(
        Command::new("/bin/bash")
            .args(["-c", &script])
            .env("PATH", "")
            .output()
            .expect("run only the prerequisite function"),
    )
}

#[test]
fn given_missing_tool_when_preflight_runs_then_it_fails_and_names_tool() {
    let Some(out) = preflight("absent-gate-tool") else {
        return;
    };
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "MISSING TOOL: absent-gate-tool\n"
    );
}

#[test]
fn given_multiple_missing_tools_when_preflight_runs_then_all_are_named() {
    let Some(out) = preflight("absent-gate-tool absent-other-tool") else {
        return;
    };
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "MISSING TOOL: absent-gate-tool\nMISSING TOOL: absent-other-tool\n"
    );
}

#[test]
fn given_present_tools_when_preflight_runs_then_it_succeeds() {
    let Some(out) = preflight("printf test") else {
        return;
    };
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
}

#[test]
fn fixtures_remain_valid() {
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u128>(case.arg(0))
    });
}
