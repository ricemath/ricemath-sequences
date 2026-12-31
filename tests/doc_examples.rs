//! README examples and documentation acceptance checks.
mod common;
mod tool_present;
use core::fmt::Write;
use tool_present::tool_present;

#[test]
fn given_readme_when_scanned_then_sections_and_root_functions_are_present() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let (_, rest) = remaining.split_once(heading).unwrap();
        remaining = rest;
    }
    let root = include_str!("../src/lib.rs");
    let reference = include_str!("../docs/pages/functions.md");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if declaration.starts_with("error::")
            || declaration.starts_with("uint::")
            || declaration.starts_with("number::{ExactNumber, Fraction}")
        {
            continue;
        }
        let names = declaration.split_once("::{").map_or_else(
            || declaration.rsplit("::").next().unwrap(),
            |(_, names)| names.trim_end_matches('}'),
        );
        for name in names.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            assert!(
                readme.contains(&format!("\n### `{name}`\n")),
                "missing {name}"
            );
            let heading = format!("### `{name}`\n");
            let section = readme
                .split_once(&heading)
                .unwrap()
                .1
                .split("\n### ")
                .next()
                .unwrap();
            let plain = reference
                .split_once(&heading)
                .unwrap()
                .1
                .lines()
                .find(|line| line.starts_with("**In plain words:**"))
                .unwrap();
            assert!(
                section.lines().any(|line| line == plain),
                "plain words: {name}"
            );
        }
    }
    assert!(readme.contains("dimensionless"));
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "PROVENANCE.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(shown.status.success(), "tools/parts.py --show failed");
    let provenance = String::from_utf8_lossy(&shown.stdout);
    assert!(provenance.contains("| Source | Locator | Read |"));
}

#[test]
fn documentation_examples_replay_the_definition() {
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u64>(case.arg(0))
    });
}

fn dependency_artifacts() -> Vec<std::path::PathBuf> {
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/debug/build");
    let mut directories = vec![target];
    let mut artifacts = Vec::new();
    while let Some(directory) = directories.pop() {
        if let Ok(entries) = std::fs::read_dir(directory) {
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_dir() {
                    directories.push(path);
                } else if path
                    .extension()
                    .is_some_and(|extension| extension == "rlib")
                {
                    artifacts.push(path);
                }
            }
        }
    }
    artifacts
}

fn compile_readme(source: &str, directory: &std::path::Path) -> std::path::PathBuf {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let artifacts = dependency_artifacts();
    let number_core = artifacts
        .iter()
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("libricemath_core-"))
        })
        .expect("Cargo builds ricemath-core as a test dependency");
    let library = directory.join("libricemath_sequences.rlib");
    let output = Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-name=ricemath_sequences",
            "--crate-type=rlib",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
        .args(
            artifacts
                .iter()
                .filter_map(|path| path.parent())
                .map(|parent| format!("-Ldependency={}", parent.display())),
        )
        .arg("--extern")
        .arg(format!("num_core={}", number_core.display()))
        .env("CARGO_PKG_VERSION", env!("CARGO_PKG_VERSION"))
        .arg("-o")
        .arg(&library)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let binary = directory.join(format!("readme_examples{}", std::env::consts::EXE_SUFFIX));
    let mut compiler = Command::new("rustc")
        .args(["--edition=2024", "--crate-name=readme_examples", "-"])
        .args(
            artifacts
                .iter()
                .filter_map(|path| path.parent())
                .map(|parent| format!("-Ldependency={}", parent.display())),
        )
        .arg("--extern")
        .arg(format!("ricemath_sequences={}", library.display()))
        .arg("-o")
        .arg(&binary)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    compiler
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = compiler.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    binary
}

/// Compares the `host:` line of `rustc -vV` with this program's processor (`arch`) and system
/// (`os`, as in `std::env::consts`). `Ok(Some(line))` is the skip line when they differ, and
/// `Ok(None)` when rustc builds for this system. An error when the text has no host line.
fn host_skip_reason(verbose: &str, arch: &str, os: &str) -> Result<Option<String>, String> {
    let host = verbose
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or_else(|| String::from("rustc -vV has no host line"))?
        .trim();
    let host_arch = host.split('-').next().unwrap_or_default();
    let host_os = host
        .split('-')
        .find_map(|part| match part {
            "linux" => Some("linux"),
            "darwin" => Some("macos"),
            "windows" => Some("windows"),
            "freebsd" | "netbsd" | "openbsd" => Some(part),
            _ => None,
        })
        .ok_or_else(|| format!("rustc host has no known system: {host}"))?;
    if host_arch == arch && host_os == os {
        Ok(None)
    } else {
        Ok(Some(format!(
            "skipped: rustc builds for {host}; this program runs on {arch} {os}"
        )))
    }
}

#[test]
fn given_rustc_host_when_compared_then_native_runs_and_other_systems_skip() {
    let linux = "rustc 1.0.0\nhost: x86_64-unknown-linux-gnu\nrelease: 1.0.0\n";
    assert_eq!(host_skip_reason(linux, "x86_64", "linux"), Ok(None));
    assert_eq!(
        host_skip_reason(linux, "aarch64", "linux"),
        Ok(Some(String::from(
            "skipped: rustc builds for x86_64-unknown-linux-gnu; this program runs on aarch64 linux"
        )))
    );
    assert!(
        host_skip_reason(linux, "x86_64", "macos")
            .unwrap()
            .is_some()
    );
    let darwin = "rustc 1.0.0\nhost: aarch64-apple-darwin\n";
    assert_eq!(host_skip_reason(darwin, "aarch64", "macos"), Ok(None));
    assert!(
        host_skip_reason(darwin, "x86_64", "macos")
            .unwrap()
            .is_some()
    );
    assert!(host_skip_reason("rustc 1.0.0\nrelease: 1.0.0\n", "x86_64", "linux").is_err());
}

#[test]
fn given_readme_examples_when_run_then_each_prints_its_result() {
    let verbose = std::process::Command::new("rustc")
        .arg("-vV")
        .output()
        .unwrap();
    let verbose = String::from_utf8(verbose.stdout).unwrap();
    if let Some(line) =
        host_skip_reason(&verbose, std::env::consts::ARCH, std::env::consts::OS).unwrap()
    {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "the gate runs the examples: {line}"
        );
        println!("{line}");
        return;
    }
    let readme = include_str!("../README.md");
    let mut source = String::new();
    let mut main = String::from("fn main() {\n");
    let mut expected = String::new();
    let mut count = 0;
    for (index, block) in readme.split("```rust\n").skip(1).enumerate() {
        let (body, rest) = block.split_once("```").unwrap();
        let printed = rest
            .strip_prefix("\n")
            .unwrap()
            .split_once("```text\n")
            .unwrap()
            .1
            .split_once("\n```")
            .unwrap()
            .0;
        if body.contains("fn main()") {
            source.push_str(&body.replacen("fn main()", &format!("fn example_{index}()"), 1));
            writeln!(main, "example_{index}();").unwrap();
        } else {
            writeln!(
                source,
                "fn example_{index}() -> impl core::fmt::Debug {{\n{body}}}"
            )
            .unwrap();
            writeln!(main, "println!(\"{{:?}}\", example_{index}());").unwrap();
        }
        expected.push_str(printed);
        expected.push('\n');
        count += 1;
    }
    assert_eq!(count, 46, "every quick start and function has an example");
    source.push_str(&main);
    source.push_str("}\n");
    // Linking a Rust binary needs the C compiler driver `cc`; without it the Rust checks above
    // already ran, and the example run is skipped (an error in the gate).
    if !tool_present("cc", "--version") {
        return;
    }
    let directory = std::env::temp_dir().join(format!("ricemath-readme-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let binary = compile_readme(&source, &directory);
    let output = std::process::Command::new(binary).output().unwrap();
    std::fs::remove_dir_all(directory).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
}

fn worked_example_blocks(document: &str, language: &str) -> Vec<(String, String)> {
    document
        .split(&format!("```{language}\n"))
        .skip(1)
        .map(|block| {
            let (body, rest) = block.split_once("```").unwrap();
            let printed = rest
                .strip_prefix("\n\n```text\n")
                .unwrap()
                .split_once("\n```")
                .unwrap()
                .0;
            (body.to_owned(), printed.to_owned())
        })
        .collect()
}

#[test]
fn given_worked_examples_when_run_then_rust_and_python_print_the_results() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pages = root.join("docs/pages");
    if !pages.is_dir() {
        println!("skipped: docs/pages is absent in the unpacked crate");
        return;
    }
    let document = std::fs::read_to_string(pages.join("examples.md")).unwrap();
    let rust = worked_example_blocks(&document, "rust");
    let python = worked_example_blocks(&document, "python");
    assert!(rust.len() >= 3, "at least three Rust examples are required");
    assert_eq!(rust.len(), python.len(), "each example has both languages");
    let rust_results: Vec<_> = rust.iter().map(|(_, result)| result).collect();
    let python_results: Vec<_> = python.iter().map(|(_, result)| result).collect();
    assert_eq!(rust_results, python_results, "language results differ");

    let mut source = String::new();
    let mut main = String::from("fn main() {\n");
    let mut expected = String::new();
    for (index, (body, printed)) in rust.iter().enumerate() {
        source.push_str(&body.replacen("fn main()", &format!("fn worked_{index}()"), 1));
        writeln!(main, "worked_{index}();").unwrap();
        expected.push_str(printed);
        expected.push('\n');
    }
    source.push_str(&main);
    source.push_str("}\n");
    let directory = std::env::temp_dir().join(format!("ricemath-worked-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let binary = compile_readme(&source, &directory);
    let output = std::process::Command::new(binary).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);

    if tool_present("python3", "--version") {
        for (body, printed) in python {
            let output = std::process::Command::new("python3")
                .arg("-I")
                .arg("-c")
                .arg(body)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                format!("{printed}\n")
            );
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

fn quoted_field<'a>(document: &'a str, key: &str) -> Vec<&'a str> {
    let value = document
        .lines()
        .find(|line| line.starts_with(&format!("{key} = ")))
        .unwrap();
    value.split('"').skip(1).step_by(2).collect()
}

#[test]
fn given_metadata_when_checked_then_search_fields_meet_package_limits() {
    let package = include_str!("../Cargo.toml");
    let description = env!("CARGO_PKG_DESCRIPTION");
    assert_ne!(description, "");
    assert!(description.chars().count() <= 200);
    let keywords = quoted_field(package, "keywords");
    assert!((1..=5).contains(&keywords.len()));
    for keyword in keywords {
        assert!(keyword.len() <= 20);
        assert!(keyword.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'));
    }
    for category in quoted_field(package, "categories") {
        assert!(["science", "no-std", "algorithms"].contains(&category));
    }
    let metadata = include_str!("../docs/metadata.toml");
    let descriptions = quoted_field(metadata, "description");
    let description = descriptions.first().copied().unwrap();
    assert_ne!(description, "");
    assert!(description.chars().count() <= 350);
    let topics = quoted_field(metadata, "topics");
    assert!((1..=20).contains(&topics.len()));
    for topic in topics {
        assert!(topic.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'));
    }
    let (_, phrases) = metadata.split_once("search_phrases = [").unwrap();
    let phrases = phrases.split(']').next().unwrap();
    let phrases: Vec<_> = phrases.split('"').skip(1).step_by(2).collect();
    assert!((10..=20).contains(&phrases.len()));
    assert!(phrases.iter().all(|phrase| !phrase.trim().is_empty()));
}

#[test]
fn given_validation_report_when_summed_then_readme_counts_match() {
    let report = include_str!("../docs/validation-report.json");
    let readme = include_str!("../README.md");
    for (field, label) in [
        ("rows", "replays"),
        ("error_rows", "explicit error rows"),
        ("type_overflow_rows", "additional u64 type-overflow rows"),
        ("x_rows", "successful sympy comparisons"),
    ] {
        let key = format!("\"{field}\":");
        let total: usize = report
            .split(&key)
            .skip(1)
            .map(|value| {
                value
                    .split(|c: char| !c.is_ascii_digit())
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()
            })
            .sum();
        assert!(readme.contains(&format!("{total} {label}")));
    }
}

#[test]
fn given_guides_when_read_then_sections_and_executable_blocks_match() {
    let tests = include_str!("doc_examples.rs");
    for page in [
        "fibonacci-and-lucas-numbers",
        "binomial-catalan-bell-and-stirling-numbers",
        "factorials-and-figurate-numbers",
        "integer-partition-numbers",
        "test-primality-and-find-primes",
        "totient-mobius-and-divisor-functions",
        "binomial-mobius-and-euler-transforms",
        "find-and-evaluate-linear-recurrences",
    ] {
        let guide = std::fs::read_to_string(format!("docs/guide/{page}.md")).unwrap();
        assert!(guide.lines().count() <= 70);
        for section in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(section), "{page}: {section}");
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1);
        for block in blocks {
            let body = block.split("```").next().unwrap();
            let indented = body
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        String::new()
                    } else {
                        format!("    {line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(tests.contains(&indented), "{page}: missing executable copy");
        }
    }
}

#[test]
fn fibonacci_and_lucas_numbers_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sequences::{Error, fibonacci, fibonacci_index, fibonacci_into, lucas};
    use std::io::{Write, stdout};

    let n = 10_u32; // Dimensionless, zero-based index.
    let term = fibonacci::<u64>(n)?;
    let companion = lucas::<u64>(n)?;
    let mut prefix = [0_u64; 11];
    fibonacci_into(&mut prefix)?;
    assert_eq!(prefix.last(), Some(&term));
    assert_eq!(fibonacci_index(u128::from(term)), Some(n));
    assert!(matches!(fibonacci::<u64>(94), Err(Error::Overflow { .. })));
    writeln!(stdout(), "F({n})={term}, L({n})={companion}; {prefix:?}")?;
    Ok(())
}

#[test]
fn binomial_catalan_bell_and_stirling_numbers_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sequences::{bell, binomial, catalan, stirling1, stirling2};
    use std::io::{Write, stdout};

    let n = 5_u32; // Dimensionless element count or Catalan index.
    let k = 2_u32; // Dimensionless subset size, block count, or cycle count.
    let choices = binomial::<u64>(u64::from(n), u64::from(k))?;
    let catalan_term = catalan::<u64>(n)?;
    let sets = bell::<u64>(n)?;
    let blocks = stirling2::<u64>(n, k)?;
    let cycles = stirling1::<u64>(n, k)?;
    assert_eq!(binomial::<u64>(0, 1)?, 0);
    writeln!(stdout(), "choices={choices}, Catalan={catalan_term}")?;
    writeln!(stdout(), "Bell={sets}, S2={blocks}, unsigned S1={cycles}")?;
    Ok(())
}

#[test]
fn factorials_and_figurate_numbers_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sequences::{double_factorial, factorial, polygonal, polygonal_index};
    use ricemath_sequences::{pyramidal, subfactorial};
    use std::io::{Write, stdout};

    let n = 5_u32; // Dimensionless count or index.
    let sides = 3_u32; // Dimensionless number of polygon sides.
    let permutations = factorial::<u64>(n)?;
    let alternate = double_factorial::<u64>(n)?;
    let derangements = subfactorial::<u64>(n)?;
    let figurate = polygonal::<u64>(sides, u64::from(n))?;
    let stacked = pyramidal::<u64>(sides, u64::from(n))?;
    assert_eq!(polygonal_index(sides, figurate)?, Some(u64::from(n)));
    writeln!(
        stdout(),
        "n!={permutations}, n!!={alternate}, !n={derangements}"
    )?;
    writeln!(stdout(), "polygonal={figurate}, pyramidal={stacked}")?;
    Ok(())
}

#[test]
fn integer_partition_numbers_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sequences::{distinct_partitions_into, partitions_into};
    use std::io::{Write, stdout};

    let mut all = [0_u64; 6]; // Dimensionless counts at indices 0 through 5.
    let mut distinct = [0_u64; 6];
    partitions_into(&mut all)?;
    distinct_partitions_into(&mut distinct)?;
    assert!(all.iter().zip(distinct).all(|(p, q)| *p >= q));
    partitions_into(&mut [0_u64; 0])?;
    writeln!(stdout(), "p(n)={all:?}; q(n)={distinct:?}")?;
    Ok(())
}

#[test]
fn test_primality_and_find_primes_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sequences::{Error, is_prime, next_prime, nth_prime, prev_prime, primes_into};
    use std::io::{Write, stdout};

    let n = 17_u64; // Dimensionless candidate, not a prime index.
    let above = next_prime(n)?;
    let below = prev_prime(n)?;
    let mut prefix = [0_u64; 5];
    primes_into(&mut prefix);
    assert_eq!(prefix.last(), Some(&nth_prime(5)?));
    assert!(matches!(prev_prime(2), Err(Error::NoValue { .. })));
    writeln!(
        stdout(),
        "{n} prime: {}; below={below}, above={above}",
        is_prime(n)
    )?;
    writeln!(stdout(), "first primes={prefix:?}")?;
    Ok(())
}

#[test]
fn totient_mobius_and_divisor_functions_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sequences::{
        Error, big_omega, divisor_count, divisor_sigma, mobius, omega, totient,
    };
    use std::io::{Write, stdout};

    let n = 12_u64; // Dimensionless positive integer.
    assert_eq!(totient(36)?, 12);
    assert_eq!(mobius(30)?, -1);
    let divisors = divisor_count(n)?;
    let sum = divisor_sigma::<u64>(1, n)?;
    assert_eq!((divisors, sum), (6, 28));
    assert_eq!((omega(n)?, big_omega(n)?), (2, 3));
    assert!(matches!(totient(0), Err(Error::InvalidInput { .. })));
    writeln!(stdout(), "d({n})={divisors}, sigma_1({n})={sum}")?;
    Ok(())
}

#[test]
fn binomial_mobius_and_euler_transforms_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sequences::{binomial_transform, euler_transform, inverse_binomial_transform};
    use ricemath_sequences::{inverse_mobius_transform, mobius_transform};
    use std::io::{Write, stdout};

    let ones = [1_i128; 4]; // Dimensionless terms.
    let mut doubled = [0_i128; 4];
    binomial_transform(&ones, &mut doubled)?;
    assert_eq!(doubled, [1, 2, 4, 8]);
    let mut back = [0_i128; 4];
    inverse_binomial_transform(&doubled, &mut back)?;
    assert_eq!(back, ones);
    let mut unit = [0_i128; 4];
    mobius_transform(&ones, &mut unit)?;
    assert_eq!(unit, [1, 0, 0, 0]);
    inverse_mobius_transform(&unit, &mut back)?;
    assert_eq!(back, ones);
    let mut counts = [0_i128; 5];
    let mut work = [0_i128; 5];
    euler_transform(&[1_i128; 5], &mut counts, &mut work)?;
    assert_eq!(counts, [1, 2, 3, 5, 7]);
    writeln!(stdout(), "binomial={doubled:?}; euler={counts:?}")?;
    Ok(())
}

#[test]
fn find_and_evaluate_linear_recurrences_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sequences::{Error, berlekamp_massey, guess_linear_recurrence};
    use ricemath_sequences::{linear_recurrence_nth, linear_recurrence_nth_mod};
    use std::io::{Write, stdout};

    let coeffs = [1_i128, 1]; // Dimensionless: a(n) = a(n-1) + a(n-2).
    let init = [0_i128, 1];
    let mut work = [0_i128; 2];
    let term = linear_recurrence_nth(&coeffs, &init, 10, &mut work)?;
    assert_eq!(term, 55);
    let mut work_mod = [0_u64; 8];
    assert_eq!(
        linear_recurrence_nth_mod(&[1, 1], &[0, 1], 10, 7, &mut work_mod)?,
        6
    );
    let mut out = [0_u64; 8];
    let mut scratch = [0_u64; 18];
    let order = berlekamp_massey(&[0, 1, 1, 2, 3, 5, 1, 6], 7, &mut out, &mut scratch)?;
    assert_eq!(order, 2);
    let mut found = [0_i128; 8];
    let mut guess_work = [0_u64; 42];
    let seq = [0_i128, 1, 1, 2, 3, 5, 8, 13];
    assert_eq!(
        guess_linear_recurrence(&seq, &mut found, &mut guess_work)?,
        Some(2)
    );
    assert!(matches!(
        linear_recurrence_nth(&[], &[], 3, &mut []),
        Err(Error::InvalidInput { .. })
    ));
    writeln!(stdout(), "a(10)={term}; order={order}")?;
    Ok(())
}

#[test]
fn given_readme_and_guides_when_links_followed_then_every_file_exists() {
    let mut pages = vec![("README.md".to_string(), String::from("."))];
    for entry in std::fs::read_dir("docs/guide").unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        pages.push((format!("docs/guide/{name}"), String::from("docs/guide")));
    }
    for (page, base) in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for piece in text.split("](").skip(1) {
            let target = piece.split(')').next().unwrap();
            let path = target.split('#').next().unwrap();
            if path.is_empty() || path.starts_with("http") {
                continue;
            }
            let full = std::path::Path::new(&base).join(path);
            assert!(full.exists(), "{page}: broken link {target}");
        }
    }
}
