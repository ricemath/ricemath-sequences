//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its
//! full path needs only the short name. Given the built library, when read with readelf, then
//! the SONAME and the NEEDED entry are the short name.
#![cfg(target_os = "linux")]
use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const SHORT: &str = "libricemath_sequences_capi.so";

fn built_library() -> Result<PathBuf, Box<dyn Error>> {
    // The test binary sits below the profile folder; the cdylib is in that folder.
    let exe = std::env::current_exe()?;
    let parent = exe.parent().ok_or("test binary has no folder")?;
    let found = exe
        .ancestors()
        .map(|dir| dir.join(SHORT))
        .find(|candidate| candidate.exists());
    let lib = found.unwrap_or_else(|| parent.join(SHORT));
    if !lib.exists() {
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
    }
    Ok(lib)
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
    let lib = built_library()?;
    let dynamic = readelf_dynamic(&lib)?;
    assert_eq!(soname(&dynamic).as_deref(), Some(SHORT), "{dynamic}");
    Ok(())
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() -> TestResult {
    let lib = built_library()?;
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
