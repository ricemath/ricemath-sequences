//! Assistant catalogue validation through the Python API.
mod common;

use std::process::Command;

#[test]
fn assistant_catalogue_and_negative_cases() {
    common::replay("fibonacci", |c| ricemath_sequences::fibonacci::<u64>(c.arg(0)));
    for mode in ["--self-test", ""] {
        let mut command = Command::new("python3");
        command
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env("PYTHONPATH", "python")
            .args(["tools/check_assistant.py", "pyrmathsequences"]);
        if !mode.is_empty() {
            command.arg(mode);
        }
        let output = command.output().expect("run assistant checker");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
