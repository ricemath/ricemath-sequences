//! Static checks of the C release workflow and its documentation.
use std::fs;

fn read(path: &str) -> std::io::Result<String> {
    fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR")))
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let (_, spec) = line.split_once("uses:").ok_or("missing uses key")?;
        let spec = spec.trim();
        let sha = spec.split('@').nth(1).ok_or("unpinned uses")?;
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("not a 40-hex pin: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !w.contains(t) {
            return Err(format!("missing {t}"));
        }
    }
    let rel = w.split("\n  release:\n").nth(1).ok_or("no release job")?;
    if !rel.contains("if: github.event_name == 'push' && (") {
        return Err("release job is not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() -> std::io::Result<()> {
    assert_eq!(
        check_workflow(&read(".github/workflows/c-release.yml")?),
        Ok(())
    );
    Ok(())
}

#[test]
fn macos_targets_use_current_native_runners() -> std::io::Result<()> {
    let workflow = read(".github/workflows/c-release.yml")?;
    for (target, runner) in [
        ("x86_64-apple-darwin", "macos-15-intel"),
        ("aarch64-apple-darwin", "macos-15"),
    ] {
        assert!(
            workflow.contains(&format!("- target: {target}\n            os: {runner}\n")),
            "{target} must use {runner}"
        );
    }
    Ok(())
}

#[test]
fn workflow_fails_without_push_gate() -> std::io::Result<()> {
    let w =
        read(".github/workflows/c-release.yml")?.replace("github.event_name == 'push' && (", "(");
    assert!(check_workflow(&w).is_err());
    Ok(())
}

#[test]
fn workflow_fails_with_unpinned_action() -> std::io::Result<()> {
    let w = read(".github/workflows/c-release.yml")?.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(check_workflow(&w).is_err());
    Ok(())
}

#[test]
fn docs_have_prebuilt_section() -> std::io::Result<()> {
    let d = read("docs/c-api.md")?;
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-sequences/releases"));
    assert!(d.contains("ricemath-sequences-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
    Ok(())
}
