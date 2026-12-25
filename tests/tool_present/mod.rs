//! Helper for tests that start another program. The gate sets `RICEMATH_REPO_TESTS=1`; there a
//! missing program is an error. Elsewhere a missing program makes the test skip.

/// True when `program` starts. In the gate a missing program is an error, not a skip.
pub(crate) fn tool_present(program: &str, version_argument: &str) -> bool {
    let starts = std::process::Command::new(program)
        .arg(version_argument)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {program}"
    );
    if !starts {
        eprintln!("SKIP: {program} is not installed");
    }
    starts
}
