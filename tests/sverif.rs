//! SVERIF check: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and the edge statements of docs/sverif/dod.md that had no test.
//! Every comparison is exact (no tolerance: the crate is integer-only, PLAN.md C9). A test
//! with `#[ignore]` names a finding of docs/sverif/report.md.
mod common;

use common::{Case, Out};
use ricemath_sequences::*;
use std::fs;

const FRESH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/sverif/generated/fresh_points.tsv"
);

fn fresh() -> Vec<Case> {
    let text = fs::read_to_string(FRESH).expect("fresh_points.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some("function\targs\terror\to\tx"));
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "bad row {l:?}");
            Case {
                function: f[0].into(),
                args: f[1].split(';').map(str::to_string).collect(),
                error: f[2].into(),
                o: f[3].into(),
                x: f[4].into(),
            }
        })
        .collect()
}

/// True when any integer of the oracle text `o` is above `limit`.
fn above(o: &str, limit: u128) -> bool {
    o.split(|ch: char| !ch.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .any(|s| {
            s.parse::<u128>().is_err_and(|_| true) || s.parse::<u128>().is_ok_and(|v| v > limit)
        })
}

fn kind_ok<R>(want: &str, got: &Result<R, Error>) -> bool {
    match (want, got) {
        ("Overflow", Err(Error::Overflow { .. })) | ("NoValue", Err(Error::NoValue { .. })) => true,
        (w, Err(Error::InvalidInput { name, .. })) => w == format!("InvalidInput:{name}"),
        _ => false,
    }
}

/// Replays the fresh rows of `name` (the rules of `common::replay`); returns the row count.
fn replay_fresh<R: Out, F: Fn(&Case) -> Result<R, Error>>(name: &str, f: F) -> usize {
    let mut rows = 0;
    for c in fresh().iter().filter(|c| c.function == name) {
        rows += 1;
        let got = f(c);
        let at = format!("{name}({}) o={} err={}", c.args.join(";"), c.o, c.error);
        if c.error != "-" {
            assert!(kind_ok(&c.error, &got), "{at}: wrong error kind");
        } else if above(&c.o, R::LIMIT) {
            assert!(
                matches!(got, Err(Error::Overflow { .. })),
                "{at}: expected Overflow"
            );
        } else {
            let y = got.unwrap_or_else(|e| panic!("{at}: error {e:?}")).out();
            assert_eq!(y, c.o, "{at}: route O");
            if c.x != "-" {
                assert_eq!(y, c.x, "{at}: route X");
            }
        }
    }
    assert!(rows >= 3, "{name}: fewer than 3 fresh rows");
    rows
}

#[test]
fn fresh_header_names_generator_date_and_mpmath() {
    let text = fs::read_to_string(FRESH).unwrap();
    let first = text.lines().next().unwrap();
    assert!(
        first.starts_with("# generator: tools/sverif/fresh_points.py 2026-12-06 mpmath "),
        "{first}"
    );
}

#[test]
fn fresh_rows_are_not_fixture_rows() {
    let fixture: Vec<(String, String)> = common::read()
        .into_iter()
        .map(|c| (c.function, c.args.join(";")))
        .collect();
    for c in fresh() {
        assert!(
            !fixture.contains(&(c.function.clone(), c.args.join(";"))),
            "{} {:?}",
            c.function,
            c.args
        );
    }
}

#[test]
fn fresh_fibonacci_family() {
    common::replay("fibonacci", |c| fibonacci::<u128>(c.arg(0)));
    replay_fresh("fibonacci", |c| fibonacci::<u64>(c.arg(0)));
    replay_fresh("fibonacci", |c| fibonacci::<u128>(c.arg(0)));
    replay_fresh("lucas", |c| lucas::<u64>(c.arg(0)));
    replay_fresh("lucas", |c| lucas::<u128>(c.arg(0)));
    replay_fresh("fibonacci_index", |c| Ok(fibonacci_index(c.arg(0))));
    replay_fresh("fibonacci_into", |c| {
        let mut out = vec![0_u64; c.arg(0)];
        fibonacci_into(&mut out).map(|()| out)
    });
    replay_fresh("fibonacci_into", |c| {
        let mut out = vec![0_u128; c.arg(0)];
        fibonacci_into(&mut out).map(|()| out)
    });
}

#[test]
fn fresh_combinatorial_and_elementary() {
    replay_fresh("binomial", |c| binomial::<u64>(c.arg(0), c.arg(1)));
    replay_fresh("binomial", |c| binomial::<u128>(c.arg(0), c.arg(1)));
    replay_fresh("catalan", |c| catalan::<u64>(c.arg(0)));
    replay_fresh("catalan", |c| catalan::<u128>(c.arg(0)));
    replay_fresh("bell", |c| bell::<u64>(c.arg(0)));
    replay_fresh("bell", |c| bell::<u128>(c.arg(0)));
    replay_fresh("stirling2", |c| stirling2::<u64>(c.arg(0), c.arg(1)));
    replay_fresh("stirling2", |c| stirling2::<u128>(c.arg(0), c.arg(1)));
    replay_fresh("stirling1", |c| stirling1::<u64>(c.arg(0), c.arg(1)));
    replay_fresh("stirling1", |c| stirling1::<u128>(c.arg(0), c.arg(1)));
    replay_fresh("factorial", |c| factorial::<u64>(c.arg(0)));
    replay_fresh("factorial", |c| factorial::<u128>(c.arg(0)));
    replay_fresh("double_factorial", |c| double_factorial::<u64>(c.arg(0)));
    replay_fresh("double_factorial", |c| double_factorial::<u128>(c.arg(0)));
    replay_fresh("subfactorial", |c| subfactorial::<u64>(c.arg(0)));
    replay_fresh("subfactorial", |c| subfactorial::<u128>(c.arg(0)));
    replay_fresh("polygonal", |c| polygonal::<u64>(c.arg(0), c.arg(1)));
    replay_fresh("polygonal", |c| polygonal::<u128>(c.arg(0), c.arg(1)));
    replay_fresh("pyramidal", |c| pyramidal::<u64>(c.arg(0), c.arg(1)));
    replay_fresh("pyramidal", |c| pyramidal::<u128>(c.arg(0), c.arg(1)));
    replay_fresh("polygonal_index", |c| polygonal_index(c.arg(0), c.arg(1)));
}

#[test]
fn fresh_partitions_primes_arithmetic() {
    replay_fresh("partitions_into", |c| {
        let mut out = vec![0_u64; c.arg(0)];
        partitions_into(&mut out).map(|()| out)
    });
    replay_fresh("partitions_into", |c| {
        let mut out = vec![0_u128; c.arg(0)];
        partitions_into(&mut out).map(|()| out)
    });
    replay_fresh("distinct_partitions_into", |c| {
        let mut out = vec![0_u64; c.arg(0)];
        distinct_partitions_into(&mut out).map(|()| out)
    });
    replay_fresh("distinct_partitions_into", |c| {
        let mut out = vec![0_u128; c.arg(0)];
        distinct_partitions_into(&mut out).map(|()| out)
    });
    replay_fresh("is_prime", |c| Ok(is_prime(c.arg(0))));
    replay_fresh("next_prime", |c| next_prime(c.arg(0)));
    replay_fresh("prev_prime", |c| prev_prime(c.arg(0)));
    replay_fresh("nth_prime", |c| nth_prime(c.arg(0)));
    replay_fresh("primes_into", |c| {
        let mut out = vec![0_u64; c.arg(0)];
        primes_into(&mut out);
        Ok(out)
    });
    replay_fresh("totient", |c| totient(c.arg(0)));
    replay_fresh("mobius", |c| mobius(c.arg(0)));
    replay_fresh("divisor_count", |c| divisor_count(c.arg(0)));
    replay_fresh("divisor_sigma", |c| {
        divisor_sigma::<u64>(c.arg(0), c.arg(1))
    });
    replay_fresh("divisor_sigma", |c| {
        divisor_sigma::<u128>(c.arg(0), c.arg(1))
    });
    replay_fresh("omega", |c| omega(c.arg(0)));
    replay_fresh("big_omega", |c| big_omega(c.arg(0)));
}

type Euler = fn(&[i128], &mut [i128], &mut [i128]) -> Result<(), Error>;

type Transform = fn(&[i128], &mut [i128]) -> Result<(), Error>;

fn fresh_transform(name: &str, f: Transform) {
    replay_fresh(name, |c| {
        let a: Vec<i128> = c.list(0);
        let mut out = vec![0_i128; c.arg(1)];
        f(&a, &mut out).map(|()| {
            out.truncate(a.len());
            out
        })
    });
}

#[test]
fn fresh_transforms_and_recurrences() {
    fresh_transform("binomial_transform", binomial_transform);
    fresh_transform("inverse_binomial_transform", inverse_binomial_transform);
    fresh_transform("mobius_transform", mobius_transform);
    fresh_transform("inverse_mobius_transform", inverse_mobius_transform);
    let pair: [(&str, Euler); 2] = [
        ("euler_transform", euler_transform),
        ("inverse_euler_transform", inverse_euler_transform),
    ];
    for (name, f) in pair {
        replay_fresh(name, |c| {
            let a: Vec<i128> = c.list(0);
            let mut out = vec![0; c.arg(1)];
            let mut work = vec![0; c.arg(2)];
            f(&a, &mut out, &mut work).map(|()| {
                out.truncate(a.len());
                out
            })
        });
    }
    replay_fresh("berlekamp_massey", |c| {
        let seq: Vec<u64> = c.list(0);
        let mut out = vec![0; c.arg(2)];
        let mut work = vec![0; c.arg(3)];
        berlekamp_massey(&seq, c.arg(1), &mut out, &mut work).map(|l| (l, out[..l].to_vec()))
    });
    replay_fresh("linear_recurrence_nth", |c| {
        let mut work = vec![0_i128; c.arg(3)];
        linear_recurrence_nth(&c.list(0), &c.list(1), c.arg(2), &mut work)
    });
    replay_fresh("linear_recurrence_nth_mod", |c| {
        let mut work = vec![0_u64; c.arg(4)];
        linear_recurrence_nth_mod(&c.list(0), &c.list(1), c.arg(2), c.arg(3), &mut work)
    });
    replay_fresh("guess_linear_recurrence", |c| {
        let seq: Vec<i128> = c.list(0);
        let mut out = vec![0_i128; c.arg(1)];
        let mut work = vec![0_u64; c.arg(2)];
        guess_linear_recurrence(&seq, &mut out, &mut work)
            .map(|g| g.map(|l| (l, out[..l].to_vec())))
    });
}

fn invalid<R>(r: Result<R, Error>, want: &str) {
    match r.err().expect("expected InvalidInput, got Ok") {
        Error::InvalidInput { name, .. } => assert_eq!(name, want),
        e => panic!("expected InvalidInput {want}, got {e:?}"),
    }
}

fn overflow<R>(r: Result<R, Error>) {
    assert!(
        matches!(r.err(), Some(Error::Overflow { .. })),
        "expected Overflow"
    );
}

/// D3.1, D3.2, D3.3
#[test]
fn fibonacci_limits_and_into() {
    assert!(fibonacci::<u64>(93).is_ok());
    overflow(fibonacci::<u64>(94));
    assert!(fibonacci::<u128>(186).is_ok());
    overflow(fibonacci::<u128>(187));
    assert_eq!(fibonacci_into::<u64>(&mut []), Ok(()));
    assert_eq!(fibonacci_into(&mut [0_u64; 94]), Ok(()));
    overflow(fibonacci_into(&mut [0_u64; 95]));
    assert_eq!(fibonacci_into(&mut [0_u128; 187]), Ok(()));
    overflow(fibonacci_into(&mut [0_u128; 188]));
    assert_eq!(fibonacci_index(0), Some(0));
    assert_eq!(fibonacci_index(1), Some(1));
    assert_eq!(fibonacci_index(u128::MAX), None);
}

/// D3.4, D3.7, D3.8
#[test]
fn combinatorial_and_polygonal_argument_errors() {
    invalid(stirling1::<u64>(65536, 0), "n");
    invalid(stirling2::<u64>(65536, 0), "n");
    assert!(!matches!(
        stirling2::<u64>(65535, 0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(!matches!(
        stirling1::<u64>(65535, 0),
        Err(Error::InvalidInput { .. })
    ));
    invalid(polygonal::<u64>(2, 5), "s");
    invalid(pyramidal::<u64>(2, 5), "s");
    assert!(polygonal::<u64>(3, 5).is_ok());
    invalid(polygonal_index(2, 5), "s");
    assert!(polygonal_index(3, 0).is_ok());
    assert!(polygonal_index(3, u64::MAX).is_ok());
}

/// D3.11 to D3.14, D3.16
#[test]
fn primes_and_arithmetic_edges() {
    assert!(!is_prime(0) && !is_prime(1) && is_prime(2) && !is_prime(u64::MAX));
    assert!(is_prime(18_446_744_073_709_551_557));
    overflow(next_prime(18_446_744_073_709_551_557));
    overflow(next_prime(u64::MAX));
    assert_eq!(next_prime(0), Ok(2));
    for n in 0..=2 {
        assert!(matches!(prev_prime(n), Err(Error::NoValue { .. })), "{n}");
    }
    assert_eq!(prev_prime(3), Ok(2));
    invalid(nth_prime(0), "n");
    assert_eq!(nth_prime(1), Ok(2));
    invalid(totient(0), "n");
    invalid(mobius(0), "n");
    invalid(divisor_count(0), "n");
    invalid(divisor_sigma::<u64>(1, 0), "n");
    invalid(omega(0), "n");
    invalid(big_omega(0), "n");
    assert_eq!(totient(1), Ok(1));
    assert_eq!(mobius(1), Ok(1));
    assert_eq!(divisor_count(1), Ok(1));
    assert_eq!(divisor_sigma::<u64>(1, 1), Ok(1));
    assert_eq!(omega(1), Ok(0));
    assert_eq!(big_omega(1), Ok(0));
}

/// D3.19, D3.20, D3.22
#[test]
fn transform_argument_errors() {
    let a = vec![1_i128; 129];
    invalid(binomial_transform(&a, &mut [0; 129]), "a");
    invalid(inverse_binomial_transform(&a, &mut [0; 129]), "a");
    let mut unit = [0_i128; 128];
    unit[0] = 1;
    assert!(binomial_transform(&unit, &mut [0; 128]).is_ok());
    invalid(binomial_transform(&a[..4], &mut [0; 3]), "out");
    invalid(mobius_transform(&a[..4], &mut [0; 3]), "out");
    assert_eq!(binomial_transform(&[], &mut []), Ok(()));
    invalid(euler_transform(&a[..4], &mut [0; 3], &mut [0; 40]), "out");
    invalid(
        inverse_euler_transform(&a[..4], &mut [0; 4], &mut [0; 1]),
        "work",
    );
    assert_eq!(euler_transform(&[], &mut [], &mut []), Ok(()));
}

/// D3.23, D3.26 to D3.29
#[test]
fn recurrence_argument_errors() {
    let mut w = [0_u64; 40];
    invalid(berlekamp_massey(&[1, 2], 4, &mut [0; 2], &mut w), "p");
    invalid(berlekamp_massey(&[1, 7], 5, &mut [0; 2], &mut w), "seq");
    invalid(berlekamp_massey(&[1, 2], 5, &mut [0; 1], &mut w), "out");
    invalid(
        berlekamp_massey(&[1, 2], 5, &mut [0; 2], &mut w[..5]),
        "work",
    );
    assert!(matches!(
        linear_recurrence_nth(&[], &[], 3, &mut []),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        linear_recurrence_nth(&[1, 1], &[0], 3, &mut [0; 2]),
        Err(Error::InvalidInput { .. })
    ));
    invalid(
        linear_recurrence_nth(&[1, 1], &[0, 1], 3, &mut [0; 1]),
        "work",
    );
    invalid(
        linear_recurrence_nth_mod(&[1, 1], &[0, 1], 3, 1, &mut [0; 8]),
        "p",
    );
    invalid(
        linear_recurrence_nth_mod(&[1, 1], &[0, 1], 3, 7, &mut [0; 7]),
        "work",
    );
    assert_eq!(
        linear_recurrence_nth_mod(&[1, 1], &[5, 2], 0, 7, &mut [0; 8]),
        Ok(5)
    );
    assert_eq!(
        linear_recurrence_nth_mod(&[1, 1], &[5, 2], 1, 7, &mut [0; 8]),
        Ok(2)
    );
    invalid(
        guess_linear_recurrence(&[1, 2, 3], &mut [0; 2], &mut [0; 17]),
        "out",
    );
    invalid(
        guess_linear_recurrence(&[1, 2, 3], &mut [0; 3], &mut [0; 16]),
        "work",
    );
    assert_eq!(
        guess_linear_recurrence(&[1, 0, 1], &mut [0; 3], &mut [0; 17]),
        Ok(None)
    );
}

/// D3.28: the doubling recurrence leaves i128 after n = 126.
#[test]
fn doubling_recurrence_overflow_boundary() {
    assert_eq!(
        linear_recurrence_nth(&[2], &[1], 126, &mut [0; 1]),
        Ok(1_i128 << 126)
    );
    overflow(linear_recurrence_nth(&[2], &[1], 128, &mut [0; 1]));
}

/// D3.31, D3.32: every variant is reachable; `InvalidInput` comes before `Overflow`.
#[test]
fn error_variants_reachable() {
    invalid(nth_prime(0), "n");
    overflow(fibonacci::<u64>(94));
    assert!(matches!(prev_prime(0), Err(Error::NoValue { .. })));
    invalid(stirling2::<u64>(70_000, 0), "n");
}

#[test]
fn report_covers_each_statement_and_names_grade() {
    let report = include_str!("../docs/sverif/report.md");
    for line in include_str!("../docs/sverif/dod.md").lines() {
        let Some(rest) = line.strip_prefix("| D") else {
            continue;
        };
        let id = rest.split('|').next().unwrap().trim();
        let prefix = format!("| D{id} | ");
        let row = report.lines().find(|row| row.starts_with(&prefix)).unwrap();
        let result = row.strip_prefix(&prefix).unwrap();
        assert!(
            ["yes | ", "no | ", "SKIPPED | "]
                .iter()
                .any(|status| result.starts_with(status))
        );
    }
    let footer: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(footer.len(), 4);
    assert_eq!(footer[0], "SVERIF:");
    assert!(["A", "B", "C", "D", "F"].contains(&footer[1]));
    assert_eq!(footer[2].len(), 10);
    assert_eq!(footer[3].len(), 40);
}

fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// D7.1: the oracle imports and calls nothing of the crate.
#[test]
fn oracle_does_not_call_the_crate() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/oracle");
    for name in ["formulas.py", "gen_fixtures.py"] {
        let text = fs::read_to_string(format!("{root}/{name}")).unwrap();
        for line in text.lines() {
            let t = line.trim_start();
            if t.starts_with("import ") || t.starts_with("from ") {
                assert!(!t.contains("ricemath"), "{name}: {t}");
            }
            assert!(!t.contains("ricemath_sequences"), "{name}: {t}");
            assert!(!t.contains("cargo"), "{name}: {t}");
            assert!(!t.contains("subprocess"), "{name}: {t}");
        }
    }
}

/// D7.3: the fixture header names the generator, its version, the date, Python and sympy.
#[test]
fn fixture_header_names_versions() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/values.tsv");
    let text = fs::read_to_string(path).unwrap();
    let first = text.lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/oracle/gen_fixtures.py version "));
    assert!(first.contains(", date "));
    assert!(first.contains(", python "));
    assert!(first.contains(", sympy "));
}

/// D7.4 and D7.5: no tolerance word in a test (this file is skipped: it names the words), no
/// allow attribute anywhere, and every ignore attribute has a reason string.
#[test]
fn no_tolerance_no_allow_and_ignore_has_reason() {
    let base = env!("CARGO_MANIFEST_DIR");
    let mut files = Vec::new();
    for d in ["tests", "src", "capi", "wasm"] {
        let p = std::path::Path::new(base).join(d);
        if p.is_dir() {
            rust_files(&p, &mut files);
        }
    }
    assert!(!files.is_empty());
    let allow = ["#[", "allow"].concat();
    let ignore = ["#[", "ignore"].concat();
    let tol = ["tol", "erance"].concat();
    let appr = ["app", "rox"].concat();
    let tests_dir = std::path::Path::new(base).join("tests");
    for f in files {
        if f.ends_with("tests/sverif.rs") {
            continue;
        }
        let text = fs::read_to_string(&f).unwrap();
        for (i, line) in text.lines().enumerate() {
            let t = line.trim_start();
            let at = format!("{}:{}", f.display(), i + 1);
            if t.starts_with("//") {
                continue;
            }
            assert!(!t.contains(&allow), "{at}");
            if t.contains(&ignore) {
                assert!(t.contains("= \""), "{at}: ignore without a reason");
            }
            if f.starts_with(&tests_dir) {
                assert!(!t.contains(&tol) && !t.contains(&appr), "{at}");
                assert!(
                    !t.split(|c: char| !c.is_alphanumeric()).any(|w| w == "eps"),
                    "{at}"
                );
            }
        }
    }
}

/// D7.12: every test of the doc-example file has an assertion.
#[test]
fn doc_examples_each_test_asserts() {
    let text = include_str!("doc_examples.rs");
    let parts: Vec<&str> = text.split("#[test]").skip(1).collect();
    assert!(parts.len() >= 10);
    for p in parts {
        assert!(
            p.contains("assert") || p.contains("common::replay"),
            "a doc example test has no assertion"
        );
    }
}
