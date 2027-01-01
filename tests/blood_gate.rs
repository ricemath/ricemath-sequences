//! Static rules of the Blood workspace; the Blood tools themselves run only in the gate step.

use std::fs;
use std::path::Path;

fn read(name: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return None;
    }
    fs::read_to_string(root.join(name)).ok()
}

#[test]
fn workspace_pins_the_compiler() {
    let Some(text) = read("blood/workspace.blood") else {
        return;
    };
    assert!(text.contains("toolchain: \"0.0.25\""));
}

#[test]
fn library_has_no_capabilities_or_dependencies() {
    let Some(text) = read("blood/sequences/package.blood") else {
        return;
    };
    assert!(text.contains("caps: []"));
    assert!(!text.contains("deps"));
}

#[test]
fn fault_document_has_its_parts() {
    let Some(text) = read("blood/COMPILER-BUGS.md") else {
        return;
    };
    assert!(text.starts_with("# "));
    assert!(!text.contains("<!-- user-page -->"));
    assert!(text.contains("blood --version"));
}

#[test]
fn stores_are_ignored() {
    let Some(text) = read(".gitignore") else {
        return;
    };
    assert!(text.contains("blood/.blood/") && text.contains("blood/*/.blood/"));
}
