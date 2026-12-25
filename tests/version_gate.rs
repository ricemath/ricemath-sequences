//! The gate step that compares the version in `python/pyproject.toml` with the crate version.
//!
//! Each test runs the step, as `tools/gate.sh` holds it, on two small files in its own folder.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

mod tool_present;
use tool_present::tool_present;

#[cfg(unix)]
const STEP: &str = "step \"Python version equals the crate version\"\npython3 -I - <<'PY'\n";

#[cfg(unix)]
fn run_step(name: &str, python_version: &str) -> std::io::Result<Output> {
    let gate = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"))?;
    let script = gate
        .split_once(STEP)
        .and_then(|(_, rest)| rest.split_once("\nPY\n"))
        .map(|(script, _)| script)
        .ok_or_else(|| std::io::Error::other("tools/gate.sh has no version step"))?;
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(root.join("python"))?;
    fs::write(root.join("Cargo.toml"), "[package]\nversion = \"7.8.9\"\n")?;
    fs::write(
        root.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )?;
    let mut child = Command::new("python3")
        .args(["-I", "-"])
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(script.as_bytes())?;
    }
    child.wait_with_output()
}

#[cfg(unix)]
#[test]
fn given_equal_versions_when_the_gate_step_runs_then_it_passes() -> std::io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let output = run_step("version-gate-equal", "7.8.9")?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn given_a_different_python_version_when_the_gate_step_runs_then_it_fails() -> std::io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let output = run_step("version-gate-differs", "7.8.8")?;
    assert!(!output.status.success(), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        message.contains("python/pyproject.toml has 7.8.8, Cargo.toml has 7.8.9"),
        "{message}"
    );
    Ok(())
}
