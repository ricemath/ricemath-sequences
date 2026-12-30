//! Tests of `tools/bibliography.py --check` on a small sample register: the sample passes, and
//! each fault of the check is found by name. Each test builds its own folder under the target folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"Doe, J.\"]\ntitle = \"A title\"\nyear = 2000\ncontainer = \"A journal\"\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n\n[\"beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"algorithm\" }]\n";
const METHODS: &str = "# Methods\n\n## alpha\n\nA definition.\n\n## beta\n\nSteps.\n";
const SRC: &str =
    "pub fn alpha() {}\npub fn beta() {}\n#[cfg(test)]\nmod t { pub fn hidden() {} }\n";

fn put(root: &Path, rel: &str, text: &str) -> Result<(), String> {
    let path = root.join(rel);
    let parent = path.parent().ok_or("no parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| e.to_string())
}

fn tool(root: &Path, mode: &str) -> Result<(bool, String), String> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/bibliography.py");
    let out = Command::new("python3")
        .args(["-I", script, "--root"])
        .arg(root)
        .args(["--modules", "m", mode])
        .output()
        .map_err(|e| e.to_string())?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

/// A clean sample in a folder of its own, with the generated files written.
fn sample(name: &str) -> Result<PathBuf, String> {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("bibliography")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root).map_err(|e| e.to_string())?;
    }
    put(&root, "src/m.rs", SRC)?;
    put(&root, "docs/bibliography/works.toml", WORKS)?;
    put(&root, "docs/bibliography/functions.toml", FUNCS)?;
    put(&root, "docs/methods/m.md", METHODS)?;
    put(
        &root,
        "docs/missing-citations.txt",
        "beta\tno source was read\n",
    )?;
    put(&root, "docs/bibliography/first-gaps.txt", "beta\n")?;
    tool(&root, "--write")?;
    Ok(root)
}

/// The check must fail and its output must contain `needle`.
fn fails_with(root: &Path, needle: &str) -> Result<(), String> {
    let (ok, text) = tool(root, "--check")?;
    if ok || !text.contains(needle) {
        return Err(format!(
            "expected a failure with {needle:?}, got ok={ok} {text:?}"
        ));
    }
    Ok(())
}

#[test]
fn given_a_clean_sample_when_checked_then_it_passes() -> Result<(), String> {
    let root = sample("clean")?;
    let (ok, text) = tool(&root, "--check")?;
    assert!(ok, "{text}");
    Ok(())
}

#[test]
fn given_a_public_function_with_no_entry_when_checked_then_it_fails_and_names_it()
-> Result<(), String> {
    let root = sample("no_entry")?;
    put(
        &root,
        "src/m.rs",
        &format!("{SRC}pub fn gamma() {{}}\n")
            .replace("#[cfg(test)]", "pub fn gamma2() {}\n#[cfg(test)]"),
    )?;
    fails_with(&root, "gamma2: no entry")
}

#[test]
fn given_a_test_only_function_when_checked_then_it_is_not_asked_for() -> Result<(), String> {
    let root = sample("test_only")?;
    let (ok, text) = tool(&root, "--check")?;
    assert!(ok && !text.contains("hidden"), "{text}");
    Ok(())
}

#[test]
fn given_a_gap_function_missing_from_the_gap_list_when_checked_then_it_fails() -> Result<(), String>
{
    let root = sample("not_in_gaps")?;
    put(&root, "docs/missing-citations.txt", "")?;
    fails_with(&root, "beta: not complete")
}

#[test]
fn given_a_gap_name_not_in_first_gaps_when_checked_then_it_fails() -> Result<(), String> {
    let root = sample("not_first")?;
    put(&root, "docs/bibliography/first-gaps.txt", "# none\n")?;
    fails_with(
        &root,
        "beta: in the gap list but not in docs/bibliography/first-gaps.txt",
    )
}

#[test]
fn given_a_complete_function_in_the_gap_list_when_checked_then_it_fails() -> Result<(), String> {
    let root = sample("complete_in_gaps")?;
    put(&root, "docs/missing-citations.txt", "beta\tx\nalpha\tx\n")?;
    put(&root, "docs/bibliography/first-gaps.txt", "beta\nalpha\n")?;
    fails_with(&root, "alpha: complete, so remove it")
}

#[test]
fn given_a_name_not_in_src_when_checked_then_it_fails() -> Result<(), String> {
    let root = sample("no_src")?;
    put(
        &root,
        "docs/bibliography/functions.toml",
        &format!(
            "{FUNCS}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n"
        ),
    )?;
    fails_with(&root, "ghost: no such function in src/")
}

#[test]
fn given_a_ref_with_no_work_when_checked_then_it_fails() -> Result<(), String> {
    let root = sample("no_work")?;
    put(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("work = \"w1\"", "work = \"w9\""),
    )?;
    fails_with(&root, "beta: ref names no work: w9")
}

#[test]
fn given_a_via_ref_without_via_when_checked_then_it_fails() -> Result<(), String> {
    let root = sample("no_via")?;
    let funcs = FUNCS.replace(
        "locator = \"missing\", read = \"none\"",
        "locator = \"p. 1\", read = \"via\"",
    );
    put(&root, "docs/bibliography/functions.toml", &funcs)?;
    fails_with(&root, "beta: read via needs `via`")
}

#[test]
fn given_a_direct_ref_without_locator_when_checked_then_it_fails() -> Result<(), String> {
    let root = sample("no_locator")?;
    put(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("read = \"none\"", "read = \"direct\""),
    )?;
    fails_with(&root, "beta: a direct or via ref needs a locator")
}

#[test]
fn given_a_read_ref_with_a_locator_when_checked_then_the_function_is_complete() -> Result<(), String>
{
    let root = sample("complete_ref")?;
    let funcs = FUNCS.replace(
        "locator = \"missing\", read = \"none\"",
        "locator = \"p. 1\", read = \"direct\"",
    );
    put(&root, "docs/bibliography/functions.toml", &funcs)?;
    put(&root, "docs/missing-citations.txt", "")?;
    tool(&root, "--write")?;
    let (ok, text) = tool(&root, "--check")?;
    assert!(ok, "{text}");
    Ok(())
}

#[test]
fn given_a_missing_heading_when_checked_then_it_fails() -> Result<(), String> {
    let root = sample("no_heading")?;
    put(
        &root,
        "docs/methods/m.md",
        "# Methods\n\n## alpha\n\nText.\n",
    )?;
    fails_with(&root, "beta: method heading missing")
}

#[test]
fn given_a_changed_written_file_when_checked_then_it_is_written_again() -> Result<(), String> {
    let root = sample("stale")?;
    put(&root, "docs/bibliography/works.bib", "stale\n")?;
    let (_, text) = tool(&root, "--check")?;
    assert!(!text.contains("works.bib"), "{text}");
    let bib = std::fs::read_to_string(root.join("docs/bibliography/works.bib"))
        .map_err(|e| e.to_string())?;
    assert_ne!(bib, "stale\n");
    Ok(())
}

#[test]
fn given_a_spec_read_above_the_register_when_checked_then_it_fails() -> Result<(), String> {
    let root = sample("spec_read")?;
    put(
        &root,
        "spec/m.yaml",
        "citations:\n  - source: \"Doe\"\n    work: w1\n    locator: \"p. 1\"\n    read: direct\n",
    )?;
    fails_with(&root, "says more than the register")
}
