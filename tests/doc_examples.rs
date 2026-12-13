//! README examples and documentation acceptance checks.
mod common;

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
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if declaration.starts_with("error::") || declaration.starts_with("uint::") {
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
        }
    }
    assert!(readme.contains("dimensionless"));
    let provenance = include_str!("../PROVENANCE.md");
    assert!(provenance.contains("| Source | Locator | Read |"));
}

#[test]
fn documentation_examples_replay_the_definition() {
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u64>(case.arg(0))
    });
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_sequences::Error> {
    use ricemath_sequences::{Error, fibonacci, fibonacci_into};

    let mut terms = [0_u64; 12];
    fibonacci_into(&mut terms)?;
    for (n, term) in (0_u32..).zip(terms) {
        assert_eq!(fibonacci::<u64>(n)?, term);
    }
    assert!(matches!(fibonacci::<u64>(94), Err(Error::Overflow { .. })));
    assert!(fibonacci::<u128>(94).is_ok());
    Ok::<(), Error>(())
}

fn readme_example_quick_start_result() -> impl core::fmt::Debug {
    use ricemath_sequences::binomial;
    binomial::<u64>(12, 5)
}

fn readme_example_quick_start_error() -> impl core::fmt::Debug {
    use ricemath_sequences::fibonacci;
    fibonacci::<u64>(94)
}

fn readme_example_fibonacci() -> impl core::fmt::Debug {
    use ricemath_sequences::fibonacci;
    fibonacci::<u64>(10)
}

fn readme_example_lucas() -> impl core::fmt::Debug {
    use ricemath_sequences::lucas;
    lucas::<u64>(10)
}

fn readme_example_fibonacci_into() -> impl core::fmt::Debug {
    use ricemath_sequences::fibonacci_into;
    let mut out = [0_u64; 10];
    fibonacci_into(&mut out).map(|()| out)
}

fn readme_example_fibonacci_index() -> impl core::fmt::Debug {
    use ricemath_sequences::fibonacci_index;
    fibonacci_index(55)
}

fn readme_example_binomial() -> impl core::fmt::Debug {
    use ricemath_sequences::binomial;
    binomial::<u64>(12, 5)
}

fn readme_example_catalan() -> impl core::fmt::Debug {
    use ricemath_sequences::catalan;
    catalan::<u64>(10)
}

fn readme_example_bell() -> impl core::fmt::Debug {
    use ricemath_sequences::bell;
    bell::<u64>(5)
}

fn readme_example_stirling2() -> impl core::fmt::Debug {
    use ricemath_sequences::stirling2;
    stirling2::<u64>(5, 2)
}

fn readme_example_stirling1() -> impl core::fmt::Debug {
    use ricemath_sequences::stirling1;
    stirling1::<u64>(5, 2)
}

fn readme_example_factorial() -> impl core::fmt::Debug {
    use ricemath_sequences::factorial;
    factorial::<u64>(10)
}

fn readme_example_double_factorial() -> impl core::fmt::Debug {
    use ricemath_sequences::double_factorial;
    double_factorial::<u64>(9)
}

fn readme_example_subfactorial() -> impl core::fmt::Debug {
    use ricemath_sequences::subfactorial;
    subfactorial::<u64>(5)
}

fn readme_example_polygonal() -> impl core::fmt::Debug {
    use ricemath_sequences::polygonal;
    polygonal::<u64>(5, 4)
}

fn readme_example_pyramidal() -> impl core::fmt::Debug {
    use ricemath_sequences::pyramidal;
    pyramidal::<u64>(3, 4)
}

fn readme_example_polygonal_index() -> impl core::fmt::Debug {
    use ricemath_sequences::polygonal_index;
    polygonal_index(3, 21)
}

fn readme_example_partitions_into() -> impl core::fmt::Debug {
    use ricemath_sequences::partitions_into;
    let mut out = [0_u64; 10];
    partitions_into(&mut out).map(|()| out)
}

fn readme_example_distinct_partitions_into() -> impl core::fmt::Debug {
    use ricemath_sequences::distinct_partitions_into;
    let mut out = [0_u64; 10];
    distinct_partitions_into(&mut out).map(|()| out)
}

fn readme_example_is_prime() -> impl core::fmt::Debug {
    use ricemath_sequences::is_prime;
    is_prime(97)
}

fn readme_example_next_prime() -> impl core::fmt::Debug {
    use ricemath_sequences::next_prime;
    next_prime(100)
}

fn readme_example_prev_prime() -> impl core::fmt::Debug {
    use ricemath_sequences::prev_prime;
    prev_prime(100)
}

fn readme_example_primes_into() -> impl core::fmt::Debug {
    use ricemath_sequences::primes_into;
    let mut out = [0_u64; 8];
    primes_into(&mut out);
    out
}

fn readme_example_nth_prime() -> impl core::fmt::Debug {
    use ricemath_sequences::nth_prime;
    nth_prime(10)
}

fn readme_example_totient() -> impl core::fmt::Debug {
    use ricemath_sequences::totient;
    totient(36)
}

fn readme_example_mobius() -> impl core::fmt::Debug {
    use ricemath_sequences::mobius;
    mobius(30)
}

fn readme_example_divisor_count() -> impl core::fmt::Debug {
    use ricemath_sequences::divisor_count;
    divisor_count(36)
}

fn readme_example_divisor_sigma() -> impl core::fmt::Debug {
    use ricemath_sequences::divisor_sigma;
    divisor_sigma::<u64>(1, 12)
}

fn readme_example_omega() -> impl core::fmt::Debug {
    use ricemath_sequences::omega;
    omega(60)
}

fn readme_example_big_omega() -> impl core::fmt::Debug {
    use ricemath_sequences::big_omega;
    big_omega(60)
}

fn readme_example_binomial_transform() -> impl core::fmt::Debug {
    use ricemath_sequences::binomial_transform;
    let mut out = [0_i128; 4];
    binomial_transform(&[1, 2, 3, 4], &mut out).map(|()| out)
}

fn readme_example_inverse_binomial_transform() -> impl core::fmt::Debug {
    use ricemath_sequences::inverse_binomial_transform;
    let mut out = [0_i128; 4];
    inverse_binomial_transform(&[1, 3, 7, 15], &mut out).map(|()| out)
}

fn readme_example_mobius_transform() -> impl core::fmt::Debug {
    use ricemath_sequences::mobius_transform;
    let mut out = [0_i128; 6];
    mobius_transform(&[1, 2, 3, 4, 5, 6], &mut out).map(|()| out)
}

fn readme_example_inverse_mobius_transform() -> impl core::fmt::Debug {
    use ricemath_sequences::inverse_mobius_transform;
    let mut out = [0_i128; 6];
    inverse_mobius_transform(&[1, 1, 2, 2, 4, 2], &mut out).map(|()| out)
}

fn readme_example_euler_transform() -> impl core::fmt::Debug {
    use ricemath_sequences::euler_transform;
    let mut out = [0_i128; 6];
    let mut work = [0_i128; 6];
    euler_transform(&[1; 6], &mut out, &mut work).map(|()| out)
}

fn readme_example_inverse_euler_transform() -> impl core::fmt::Debug {
    use ricemath_sequences::inverse_euler_transform;
    let mut out = [0_i128; 6];
    let mut work = [0_i128; 6];
    inverse_euler_transform(&[1, 3, 6, 13, 24, 48], &mut out, &mut work).map(|()| out)
}

fn readme_example_berlekamp_massey() -> impl core::fmt::Debug {
    use ricemath_sequences::berlekamp_massey;
    let seq = [1, 1, 2, 3, 5, 8, 13, 21];
    let mut out = [0_u64; 8];
    let mut work = [0_u64; 18];
    berlekamp_massey(&seq, 101, &mut out, &mut work).map(|order| (order, out))
}

fn readme_example_linear_recurrence_nth() -> impl core::fmt::Debug {
    use ricemath_sequences::linear_recurrence_nth;
    let mut work = [0_i128; 2];
    linear_recurrence_nth(&[1, 1], &[0, 1], 10, &mut work)
}

fn readme_example_linear_recurrence_nth_mod() -> impl core::fmt::Debug {
    use ricemath_sequences::linear_recurrence_nth_mod;
    let mut work = [0_u64; 8];
    linear_recurrence_nth_mod(&[1, 1], &[0, 1], 1_000_000, 1_000_000_007, &mut work)
}

fn readme_example_guess_linear_recurrence() -> impl core::fmt::Debug {
    use ricemath_sequences::guess_linear_recurrence;
    let seq = [1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
    let mut out = [0_i128; 10];
    let mut work = [0_u64; 52];
    guess_linear_recurrence(&seq, &mut out, &mut work).map(|order| (order, out))
}

#[test]
fn given_readme_examples_when_run_then_each_prints_its_result() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let runs = vec![
        format!("{:?}", readme_example_quick_start_result()),
        format!("{:?}", readme_example_quick_start_error()),
        format!("{:?}", readme_quick_start_block_1()),
        format!("{:?}", readme_example_fibonacci()),
        format!("{:?}", readme_example_lucas()),
        format!("{:?}", readme_example_fibonacci_into()),
        format!("{:?}", readme_example_fibonacci_index()),
        format!("{:?}", readme_example_binomial()),
        format!("{:?}", readme_example_catalan()),
        format!("{:?}", readme_example_bell()),
        format!("{:?}", readme_example_stirling2()),
        format!("{:?}", readme_example_stirling1()),
        format!("{:?}", readme_example_factorial()),
        format!("{:?}", readme_example_double_factorial()),
        format!("{:?}", readme_example_subfactorial()),
        format!("{:?}", readme_example_polygonal()),
        format!("{:?}", readme_example_pyramidal()),
        format!("{:?}", readme_example_polygonal_index()),
        format!("{:?}", readme_example_partitions_into()),
        format!("{:?}", readme_example_distinct_partitions_into()),
        format!("{:?}", readme_example_is_prime()),
        format!("{:?}", readme_example_next_prime()),
        format!("{:?}", readme_example_prev_prime()),
        format!("{:?}", readme_example_primes_into()),
        format!("{:?}", readme_example_nth_prime()),
        format!("{:?}", readme_example_totient()),
        format!("{:?}", readme_example_mobius()),
        format!("{:?}", readme_example_divisor_count()),
        format!("{:?}", readme_example_divisor_sigma()),
        format!("{:?}", readme_example_omega()),
        format!("{:?}", readme_example_big_omega()),
        format!("{:?}", readme_example_binomial_transform()),
        format!("{:?}", readme_example_inverse_binomial_transform()),
        format!("{:?}", readme_example_mobius_transform()),
        format!("{:?}", readme_example_inverse_mobius_transform()),
        format!("{:?}", readme_example_euler_transform()),
        format!("{:?}", readme_example_inverse_euler_transform()),
        format!("{:?}", readme_example_berlekamp_massey()),
        format!("{:?}", readme_example_linear_recurrence_nth()),
        format!("{:?}", readme_example_linear_recurrence_nth_mod()),
        format!("{:?}", readme_example_guess_linear_recurrence()),
    ];
    let mut count = 0;
    for (block, run) in readme.split("```rust\n").skip(1).zip(&runs) {
        let (body, rest) = block.split_once("```").unwrap();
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
        assert!(tests.contains(&indented), "no tested copy of {body}");
        let printed = rest
            .split_once("```text\n")
            .and_then(|(_, text)| text.split("\n```").next())
            .unwrap();
        assert_eq!(printed, run, "printed result of {body}");
        count += 1;
    }
    assert_eq!(count, runs.len());
    assert_eq!(readme.matches("```rust\n").count(), runs.len());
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
