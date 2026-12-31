//! `tools/lint.sh` picks the languages of a branch, fails on a finding and on a missing tool.
#![cfg(unix)]
mod common;
//
// The test builds a temporary git repository with the script, two language folders and a small
// PATH of its own with fake linters, so that it needs no real tool. The script is read at run
// time from `tools/`; when that folder is absent (the unpacked crate file), the test prints a
// message and passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SYSTEM_TOOLS: [&str; 13] = [
    "sh", "bash", "git", "cut", "sort", "grep", "mktemp", "rm", "dirname", "touch", "cat", "tee",
    "test",
];

fn script() -> Option<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !dir.is_dir() {
        eprintln!("no tools folder here: check skipped");
        return None;
    }
    let path = dir.join("lint.sh");
    Some(
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display())),
    )
}

fn find_system(name: &str) -> Option<PathBuf> {
    ["/usr/bin", "/bin"]
        .iter()
        .map(|d| Path::new(d).join(name))
        .find(|p| p.exists())
}

struct Fixture {
    root: PathBuf,
    bin: PathBuf,
}

impl Fixture {
    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(&self.root)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
            .status()
            .unwrap_or_else(|e| panic!("git: {e}"));
        assert!(status.success(), "git {args:?} failed");
    }

    fn put(&self, rel: &str, text: &str) {
        let path = self.root.join(rel);
        fs::create_dir_all(path.parent().unwrap_or(&self.root)).unwrap_or_else(|e| panic!("{e}"));
        fs::write(&path, text).unwrap_or_else(|e| panic!("{e}"));
    }

    fn fake(&self, name: &str, body: &str) {
        let path = self.bin.join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap_or_else(|e| panic!("{e}"));
        let ok = Command::new("chmod")
            .arg("+x")
            .arg(&path)
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "chmod failed");
    }

    fn run(&self, args: &[&str], fail_cc: bool) -> (i32, String) {
        let out = Command::new("sh")
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(&self.root)
            .env_clear()
            .env("PATH", &self.bin)
            .env("HOME", &self.root)
            .env("FAIL_CC", if fail_cc { "1" } else { "0" })
            .output()
            .unwrap_or_else(|e| panic!("sh: {e}"));
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.code().unwrap_or(-1), text)
    }
}

fn fixture(tag: &str, text: &str) -> Fixture {
    let root = std::env::temp_dir().join(format!("lint_script_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let bin = root.join("fakebin");
    fs::create_dir_all(&bin).unwrap_or_else(|e| panic!("{e}"));
    for name in SYSTEM_TOOLS {
        if let Some(src) = find_system(name) {
            std::os::unix::fs::symlink(src, bin.join(name)).unwrap_or_else(|e| panic!("{e}"));
        }
    }
    let f = Fixture { root, bin };
    f.put("tools/lint.sh", text);
    f.put("capi/a.c", "int a(void);\n");
    f.put("wasm/a.js", "let a = 1;\n");
    for tool in ["c++", "gcc", "g++", "clang-tidy", "cppcheck"] {
        f.fake(tool, "exit 0");
    }
    f.fake("node", "exit 0");
    f.fake("tsc", "exit 0");
    f.git(&["init", "-q"]);
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "start"]);
    // The commit counts as shared: a branch that has no change of its own.
    f.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    f
}

#[test]
fn clean_branch_names_no_language() {
    let Some(text) = script() else { return };
    let f = fixture("clean", &text);
    f.fake("cc", "exit 0");
    let (code, out) = f.run(&[], false);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("lint: "), "{out}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(text) = script() else { return };
    let f = fixture("new", &text);
    f.fake("cc", "exit 0");
    f.put("wasm/new.js", "let b = 2;\n");
    let (code, out) = f.run(&[], false);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("lint: wasm is done"), "{out}");
    assert!(!out.contains("capi"), "{out}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    let Some(text) = script() else { return };
    let f = fixture("finding", &text);
    f.fake(
        "cc",
        "[ \"$FAIL_CC\" = 1 ] && { echo finding >&2; exit 1; }; exit 0",
    );
    let (code, out) = f.run(&["capi"], true);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: capi has findings"), "{out}");
}

#[test]
fn missing_tool_fails() {
    let Some(text) = script() else { return };
    let f = fixture("missing", &text);
    // No `cc` in the small PATH: the language must fail, not be skipped.
    let (code, out) = f.run(&["capi"], false);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: capi has findings"), "{out}");
}

#[test]
fn finding_in_untracked_file_is_checked() {
    let Some(text) = script() else { return };
    let f = fixture("untracked_finding", &text);
    f.fake(
        "node",
        "case \"$*\" in *wasm/new.js*) echo finding; exit 1;; esac; exit 0",
    );
    f.put("wasm/new.js", "invalid JavaScript\n");
    let (code, out) = f.run(&[], false);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: wasm has findings"), "{out}");
}

#[test]
fn missing_gofmt_fails_even_when_other_go_tools_pass() {
    let Some(text) = script() else { return };
    let f = fixture("missing_gofmt", &text);
    f.put("go/go.mod", "module example.invalid/lint\n");
    for tool in ["go", "golangci-lint", "gofumpt", "goimports", "staticcheck"] {
        f.fake(tool, "exit 0");
    }
    let (code, out) = f.run(&["go"], false);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: go has findings"), "{out}");
}

fn gate_tail() -> Option<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !dir.is_dir() {
        eprintln!("no tools folder here: gate integration check skipped");
        return None;
    }
    let gate = fs::read_to_string(dir.join("gate.sh")).unwrap();
    let (_, tail) = gate
        .split_once("# A step of a task is a file of its own:")
        .unwrap();
    let (_, tail) = tail.split_once('\n').unwrap();
    Some(tail.to_owned())
}

fn run_gate_tail(f: &Fixture, tail: &str) -> (i32, String) {
    let out = Command::new("bash")
        .args(["-euc", tail])
        .current_dir(&f.root)
        .env_clear()
        .env("PATH", &f.bin)
        .env("HOME", &f.root)
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

#[test]
fn gate_lints_all_languages_before_green() {
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u128>(case.arg(0))
    });
    let Some(text) = script() else { return };
    let Some(tail) = gate_tail() else { return };
    let f = fixture("gate_green", &text);
    f.fake("cc", "exit 0");
    let part =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.d/60-lint.sh"))
            .unwrap();
    assert!(part.lines().any(|line| line == "sh tools/lint.sh --all"));
    f.put("tools/gate.d/60-lint.sh", &part);
    let (code, out) = run_gate_tail(&f, &tail);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("lint: capi is done"), "{out}");
    assert!(out.contains("lint: wasm is done"), "{out}");
    assert_eq!(out.lines().last(), Some("GATE GREEN"), "{out}");
}

#[test]
fn gate_lint_failure_prevents_green() {
    let Some(text) = script() else { return };
    let Some(tail) = gate_tail() else { return };
    let f = fixture("gate_red", &text);
    f.fake("cc", "echo finding; exit 1");
    let part =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.d/60-lint.sh"))
            .unwrap();
    f.put("tools/gate.d/60-lint.sh", &part);
    let (code, out) = run_gate_tail(&f, &tail);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: capi has findings"), "{out}");
    assert!(!out.contains("GATE GREEN"), "{out}");
}

#[test]
fn committed_change_ignores_own_task_remote() {
    let Some(text) = script() else { return };
    let f = fixture("committed", &text);
    f.fake("cc", "exit 0");
    f.put("wasm/a.js", "let changed = true;\n");
    f.git(&["add", "wasm/a.js"]);
    f.git(&["commit", "-q", "-m", "change JavaScript"]);
    f.git(&["update-ref", "refs/remotes/origin/task/example", "HEAD"]);
    let (code, out) = f.run(&[], false);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("lint: wasm is done"), "{out}");
    assert!(!out.contains("capi"), "{out}");
}

#[test]
fn tracked_edit_lints_only_its_language() {
    let Some(text) = script() else { return };
    let f = fixture("tracked", &text);
    f.fake("cc", "exit 0");
    f.put("capi/a.c", "int changed(void);\n");
    let (code, out) = f.run(&[], false);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("lint: capi is done"), "{out}");
    assert!(!out.contains("wasm"), "{out}");
}
