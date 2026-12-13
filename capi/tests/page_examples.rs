//! Given docs/c-api.md, when the gate runs, then each C program and each function example of the page
//! compiles with the C99 flags of the gate, runs against the static library and prints the text block after it.
#![cfg(test)]
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const PRELUDE: &str = "#include <inttypes.h>\n#include <stdio.h>\n#include \"ricemath_sequences.h\"\n\nint main(void) {\n";

struct Block {
    heading: String,
    lang: String,
    body: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Split the page into fenced blocks, each with the last `###` or `##` heading above it.
fn blocks(page: &str) -> Vec<Block> {
    let mut found = Vec::new();
    let mut heading = String::new();
    let mut open: Option<Block> = None;
    for line in page.lines() {
        if let Some(block) = open.as_mut() {
            if line == "```" {
                found.extend(open.take());
            } else {
                block.body.push_str(line);
                block.body.push('\n');
            }
        } else if let Some(lang) = line.strip_prefix("```") {
            open = Some(Block {
                heading: heading.clone(),
                lang: lang.to_owned(),
                body: String::new(),
            });
        } else if line.starts_with("## ") || line.starts_with("### ") {
            line.clone_into(&mut heading);
        }
    }
    found
}

fn library() -> Result<PathBuf, String> {
    let lib = root().join("target/release/libricemath_sequences_capi.a");
    if !lib.is_file() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-sequences-capi",
            ])
            .current_dir(root())
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("cargo build of the C library failed".to_owned());
        }
    }
    Ok(lib)
}

fn run_c(source: &str, dir: &Path, lib: &Path) -> Result<String, String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (c_file, exe) = (dir.join("example.c"), dir.join("example"));
    fs::write(&c_file, source).map_err(|e| e.to_string())?;
    let built = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c_file)
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !built.status.success() {
        return Err(format!(
            "compile failed: {}\n{source}",
            String::from_utf8_lossy(&built.stderr)
        ));
    }
    let ran = Command::new(&exe).output().map_err(|e| e.to_string())?;
    if !ran.status.success() {
        return Err(format!("run failed with {:?}\n{source}", ran.status.code()));
    }
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

#[test]
fn page_examples_print_the_text_block_after_them() -> Result<(), String> {
    let page = fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let all = blocks(&page);
    let lib = library()?;
    let target = root().join("target/page-examples");
    let (mut programs, mut functions) = (0_usize, 0_usize);
    for (index, pair) in all.windows(2).enumerate() {
        let [code, text] = pair else { continue };
        if code.lang != "c" || text.lang != "text" {
            continue;
        }
        let source = if code.body.contains("int main") {
            programs += 1;
            code.body.clone()
        } else {
            functions += 1;
            let mut indented = String::new();
            for line in code.body.lines() {
                indented.push_str("  ");
                indented.push_str(line);
                indented.push('\n');
            }
            format!("{PRELUDE}{indented}\n  return 0;\n}}\n")
        };
        let got = run_c(&source, &target.join(index.to_string()), &lib)?;
        assert_eq!(got.trim_end(), text.body.trim_end(), "{}", code.heading);
    }
    assert_eq!(programs, 2, "the quick start has two complete programs");
    assert_eq!(functions, 38, "each of the 38 functions has one example");
    Ok(())
}

#[test]
fn each_function_section_has_the_parts_of_the_row() -> Result<(), String> {
    let page = fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let body = page
        .split("\n## Functions")
        .nth(1)
        .and_then(|s| s.split("\n## Errors").next())
        .ok_or("no Functions section")?;
    let sections: Vec<&str> = body.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), 38);
    for section in sections {
        for part in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "| Name | Type | Unit | Meaning | Limits |",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(
                section.contains(part),
                "{}: no {part}",
                section.lines().next().unwrap_or_default()
            );
        }
    }
    Ok(())
}
