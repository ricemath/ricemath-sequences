//! Release workflows must define what they use and install what they call.
//!
//! The workflow files are read at run time from the folder `.github/workflows`. When that folder is
//! absent (the unpacked crate file), the test prints a message and passes.

use std::path::{Path, PathBuf};

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows")
}

/// Every workflow file as (name, text); `None` when the folder is absent.
fn workflows() -> Option<Vec<(String, String)>> {
    let dir = folder();
    if !dir.is_dir() {
        eprintln!("no .github/workflows folder here: check skipped");
        return None;
    }
    let mut out = Vec::new();
    let entries =
        std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|e| panic!("cannot list entry: {e}"))
            .path();
        if path.extension().is_some_and(|x| x == "yml") {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            out.push((
                path.file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
                text,
            ));
        }
    }
    out.sort();
    Some(out)
}

/// Jobs: the text of each block under `jobs:`, a header being two spaces, a name and a colon.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
        } else if in_jobs {
            if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':')
            {
                out.push((line.trim().to_string(), String::new()));
            } else if let Some(last) = out.last_mut() {
                last.1.push_str(line);
                last.1.push('\n');
            }
        }
    }
    out
}

/// The `LIB_` names in the text.
fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(pos) = text[i..].find("LIB_") {
        let start = i + pos;
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let mut end = start + 4;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'_')
        {
            end += 1;
        }
        if before_ok && end > start + 4 {
            names.push(text[start..end].to_string());
        }
        i = end;
    }
    names
}

/// Names defined as `NAME:` keys, or exported with `NAME=` in the text.
fn defines(text: &str, name: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim_start().trim_start_matches("- ");
        t.starts_with(&format!("{name}:"))
            || t.contains(&format!("{name}=")) && t.contains("GITHUB_ENV")
    })
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    let Some(files) = workflows() else { return };
    let mut missing = Vec::new();
    for (file, text) in &files {
        for name in lib_names(text) {
            // `-e NAME` passes a name on; it needs the definition too.
            if !defines(text, &name) {
                missing.push(format!("{file}: {name}"));
            }
        }
    }
    missing.sort();
    missing.dedup();
    assert!(missing.is_empty(), "undefined LIB_ names: {missing:?}");
}

/// Each job whose text calls `tool` must have `needle` before the first call.
fn check_installed(tool: &str, installed_by: impl Fn(&str) -> bool) {
    let Some(files) = workflows() else { return };
    let mut bad = Vec::new();
    for (file, text) in &files {
        for (job, body) in jobs(text) {
            let call = body.lines().position(|l| {
                let t = l.trim_start();
                !t.starts_with('#')
                    && (t.contains(&format!("{tool} ")) || t.starts_with(&format!("run: {tool}")))
                    && !t.contains("pip install")
                    && !t.contains("apt-get install")
            });
            let Some(call) = call else { continue };
            let before: String = body.lines().take(call).collect::<Vec<_>>().join("\n");
            if !installed_by(&before) {
                bad.push(format!("{file}: {job}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{tool} is called with no earlier install in: {bad:?}"
    );
}

#[test]
fn cpanm_is_installed_with_perl5lib_before_use() {
    check_installed("cpanm", |before| {
        before.contains("install -y cpanminus")
            && before.contains("PERL5LIB=$HOME/perl5/lib/perl5")
            && before.contains("GITHUB_ENV")
    });
}

#[test]
fn pytest_is_installed_before_use() {
    check_installed("python -m pytest", |b| {
        b.contains("pytest") && b.contains("pip install")
    });
    check_installed("\"$py/python\" -m pytest", |b| {
        b.contains("pytest") && b.contains("pip install")
    });
    check_installed("\"$python_path\" -m pytest", |b| {
        b.contains("pytest") && b.contains("pip install")
    });
    check_installed("\"$venv/python\" -m pytest", |b| {
        b.contains("pytest") && b.contains("pip install")
    });
}

#[test]
fn java_jobs_have_the_setup_java_step() {
    let Some(files) = workflows() else { return };
    let mut bad = Vec::new();
    for (file, text) in &files {
        assert!(
            !text.contains("JAVA_HOME_"),
            "{file}: a machine-specific JAVA_HOME_ name is used"
        );
        for (job, body) in jobs(text) {
            let call = body.lines().position(|l| {
                let t = l.trim_start();
                !t.starts_with('#') && ["javac ", "java ", "mvn "].iter().any(|c| t.contains(c))
            });
            let Some(call) = call else { continue };
            let before: String = body.lines().take(call).collect::<Vec<_>>().join("\n");
            if !(before.contains("actions/setup-java@") && before.contains("java-version: '25'")) {
                bad.push(format!("{file}: {job}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "Java is used without setup-java in: {bad:?}"
    );
}

#[test]
fn lib_name_finder_sees_a_use_and_a_definition() {
    assert_eq!(lib_names("x \"$LIB_A\" ${LIB_B}"), vec!["LIB_A", "LIB_B"]);
    assert!(defines("env:\n  LIB_A: 1\n", "LIB_A"));
    assert!(!defines("run: echo $LIB_A\n", "LIB_A"));
}
