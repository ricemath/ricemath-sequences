//! Each wheel job stages the licence files before `maturin build` and checks its wheels before the upload.
//!
//! The workflow text is read from `.github/workflows/wheels.yml`. A step that runs `maturin build`
//! must call `tools/python/stage_licences.sh` earlier in the same step; a job that builds wheels must
//! call `tools/python/check_wheel_licences.py` after its build. A changed copy of the text is refused.

use std::path::{Path, PathBuf};
use std::process::Command;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";
const BUILD: &str = "maturin build";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn workflow() -> String {
    let path = root().join(".github/workflows/wheels.yml");
    match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

/// Line ranges of the jobs: a job header is a line with two spaces, a name and a colon.
fn job_blocks(text: &str) -> Vec<Vec<&str>> {
    let mut jobs: Vec<Vec<&str>> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_header = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':')
            && line.len() > 3;
        if is_header {
            jobs.push(vec![line]);
        } else if let Some(job) = jobs.last_mut() {
            job.push(line);
        }
    }
    jobs
}

/// Step blocks of one job: a step starts at a line with six spaces, then `- name:` or `- uses:`.
fn step_blocks<'a>(job: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut steps: Vec<Vec<&str>> = Vec::new();
    for line in job {
        let starts = line.starts_with("      - name:") || line.starts_with("      - uses:");
        if starts {
            steps.push(vec![line]);
        } else if let Some(step) = steps.last_mut() {
            step.push(line);
        }
    }
    steps
}

/// Returns one fault per step or job that breaks the rule. An empty list means the text passes.
fn faults(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for job in job_blocks(text) {
        let job_name = job.first().copied().unwrap_or("").trim().to_string();
        let mut build_seen = false;
        for step in step_blocks(&job) {
            let builds = step.iter().any(|line| line.contains(BUILD));
            if !builds {
                continue;
            }
            build_seen = true;
            let staged_before = step
                .iter()
                .take_while(|line| !line.contains(BUILD))
                .any(|line| line.contains(STAGE));
            if !staged_before {
                let title = step.first().copied().unwrap_or("").trim().to_string();
                found.push(format!(
                    "{job_name} / {title}: no call of {STAGE} before {BUILD}"
                ));
            }
        }
        if build_seen && !job.iter().any(|line| line.contains(CHECK)) {
            found.push(format!("{job_name}: no call of {CHECK} after {BUILD}"));
        }
    }
    found
}

#[test]
fn every_maturin_build_step_stages_the_licence_files_first() {
    let text = workflow();
    let builds = text.lines().filter(|line| line.contains(BUILD)).count();
    assert!(
        builds >= 3,
        "the workflow should build wheels in three steps, found {builds}"
    );
    let found = faults(&text);
    assert!(found.is_empty(), "workflow faults: {found:?}");
}

#[test]
fn a_step_without_the_stage_call_is_refused() {
    let changed = workflow().replace(&format!("bash {STAGE}"), "true");
    assert!(
        changed.lines().all(|line| !line.contains(STAGE)),
        "the copy must have no stage call"
    );
    let found = faults(&changed);
    assert!(
        found.iter().any(|fault| fault.contains(STAGE)),
        "a changed copy with no stage call must fail, faults: {found:?}"
    );
}

#[test]
fn a_wheel_job_without_the_check_is_refused() {
    let changed = workflow().replace(CHECK, "true");
    let found = faults(&changed);
    assert!(
        found.iter().any(|fault| fault.contains(CHECK)),
        "a changed copy with no check call must fail, faults: {found:?}"
    );
}

#[test]
fn removing_the_first_stage_call_is_refused() {
    let text = workflow();
    let moved = text.replacen(&format!("bash {STAGE}\n"), "", 1);
    let found = faults(&moved);
    assert!(
        found.iter().any(|fault| fault.contains(STAGE)),
        "removing the first stage call must fail, faults: {found:?}"
    );
}

fn checker(folder: &Path, mode: &str) -> bool {
    let driver = r"
import pathlib
import sys
import zipfile
folder, mode, root = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3])
folder.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(folder / 'pkg-0.1.2-py3-none-any.whl', 'w') as wheel:
    wheel.writestr('pkg/__init__.py', '')
    for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):
        if mode == 'missing' and name == 'NOTICE':
            continue
        data = (root / name).read_bytes()
        if mode == 'crlf':
            data = data.replace(b'\n', b'\r\n')
        if mode == 'changed' and name == 'NOTICE':
            data += b'edited\n'
        wheel.writestr('pkg-0.1.2.dist-info/licenses/' + name, data)
";
    let built = Command::new("python3")
        .args(["-I", "-c", driver])
        .arg(folder)
        .arg(mode)
        .arg(root())
        .status();
    match built {
        Ok(status) if status.success() => {}
        other => panic!("cannot make the test wheel: {other:?}"),
    }
    let run = Command::new("python3")
        .args(["-I"])
        .arg(root().join(CHECK))
        .arg(folder)
        .status();
    match run {
        Ok(status) => status.success(),
        Err(error) => panic!("cannot run {CHECK}: {error}"),
    }
}

#[test]
fn the_wheel_check_accepts_equal_and_line_end_changed_licence_files_and_refuses_others() {
    let base = std::env::temp_dir().join(format!("wheel-licences-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    assert!(
        checker(&base.join("good"), "good"),
        "equal copies must pass"
    );
    assert!(checker(&base.join("crlf"), "crlf"), "CRLF copies must pass");
    assert!(
        !checker(&base.join("changed"), "changed"),
        "a changed NOTICE must be refused"
    );
    assert!(
        !checker(&base.join("missing"), "missing"),
        "a missing NOTICE must be refused"
    );
    let _ = std::fs::remove_dir_all(&base);
}
