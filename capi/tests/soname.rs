//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its
//! full path needs only the short name. Given the built library, when read with readelf, then
//! the SONAME and the NEEDED entry are the short name.
#![cfg(target_os = "linux")]
use core::error::Error;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const SHORT: &str = "libricemath_sequences_capi.so";

/// The places of the shared library, in the order of the search: the folder of the target
/// (debug, then release), then the folder of the target triple, when one is named.
fn candidates(target: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![target.join("debug")];
    let triple = std::env::var_os("CARGO_BUILD_TARGET").map(PathBuf::from);
    if let Some(t) = &triple {
        dirs.push(target.join(t).join("debug"));
    }
    dirs.push(target.join("release"));
    if let Some(t) = &triple {
        dirs.push(target.join(t).join("release"));
    }
    dirs.into_iter().map(|d| d.join(SHORT)).collect()
}

/// True when the test runs for musl (Alpine) or for a target other than the build machine,
/// where Rust may make no shared library with its usual settings.
fn no_shared_library_expected() -> bool {
    cfg!(target_env = "musl") || std::env::var_os("CARGO_BUILD_TARGET").is_some()
}

/// Returns the shared library, or `None` (after one line on stdout) when this target makes none.
fn built_library() -> Result<Option<PathBuf>, Box<dyn Error>> {
    // Always build first: an old file in the target folder must not be read.
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-sequences-capi",
        ])
        .status()?;
    if !status.success() {
        return Err("cargo build failed".into());
    }
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    };
    if let Some(lib) = candidates(&target).into_iter().find(|p| p.exists()) {
        return Ok(Some(lib));
    }
    if no_shared_library_expected() {
        // Written through stdout directly, so the test needs no lint exception.
        writeln!(
            std::io::stdout(),
            "soname: no shared library under {} on this target (musl or cross build); test skipped",
            target.display()
        )?;
        return Ok(None);
    }
    Err(format!("missing {SHORT} under {}", target.display()).into())
}

fn readelf_dynamic(lib: &Path) -> Result<String, Box<dyn Error>> {
    let out = Command::new("readelf").arg("-d").arg(lib).output()?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn soname(dynamic: &str) -> Option<String> {
    dynamic
        .lines()
        .find_map(|l| l.split("Library soname: [").nth(1))
        .and_then(|s| s.split(']').next())
        .map(str::to_owned)
}

fn needed(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter_map(|l| l.split("Shared library: [").nth(1))
        .filter_map(|s| s.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn shared_library_has_short_soname() -> TestResult {
    let Some(lib) = built_library()? else {
        return Ok(());
    };
    let dynamic = readelf_dynamic(&lib)?;
    assert_eq!(soname(&dynamic).as_deref(), Some(SHORT), "{dynamic}");
    Ok(())
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() -> TestResult {
    let Some(lib) = built_library()? else {
        return Ok(());
    };
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let src = dir.join("main.c");
    let exe = dir.join("main");
    fs::write(&src, "int main(void) { return 0; }\n")?;
    let status = Command::new("cc")
        .arg("-o")
        .arg(&exe)
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .status()?;
    if !status.success() {
        return Err("link failed".into());
    }
    let dynamic = readelf_dynamic(&exe)?;
    let names = needed(&dynamic);
    assert!(names.iter().any(|n| n == SHORT), "{names:?}");
    assert!(names.iter().all(|n| !n.contains('/')), "{names:?}");
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
