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
    let mut successes = 0;
    for c in fresh().iter().filter(|c| c.function == name) {
        rows += 1;
        let got = f(c);
        // D4.25: repeat every fresh call, including its error result.
        assert_eq!(got.as_ref().map(Out::out), f(c).as_ref().map(Out::out));
        let at = format!("{name}({}) o={} err={}", c.args.join(";"), c.o, c.error);
        if c.error != "-" {
            assert!(kind_ok(&c.error, &got), "{at}: wrong error kind");
        } else if above(&c.o, R::LIMIT) {
            assert!(
                matches!(got, Err(Error::Overflow { .. })),
                "{at}: expected Overflow"
            );
        } else {
            successes += 1;
            let y = got.unwrap_or_else(|e| panic!("{at}: error {e:?}")).out();
            assert_eq!(y, c.o, "{at}: route O");
            if c.x != "-" {
                assert_eq!(y, c.x, "{at}: route X");
            }
        }
    }
    assert!(rows >= 3, "{name}: fewer than 3 fresh rows");
    assert!(
        successes > 0 || fixture_exhausts_successes(name),
        "{name}: no successful fresh rows"
    );
    rows
}

/// True when the fixture already holds every successful input `0..=max` of a one-argument
/// family, so no fresh (non-fixture) successful input exists.
fn fixture_exhausts_successes(name: &str) -> bool {
    let ok: Vec<u32> = common::read()
        .iter()
        .filter(|c| c.function == name && c.error == "-" && c.args.len() == 1)
        .map(|c| c.arg::<u32>(0))
        .collect();
    let max = ok.iter().copied().max().map_or(0, |m| m as usize + 1);
    !ok.is_empty() && ok.len() == max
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

// Given the generated TSV, when binomial, berlekamp_massey, linear_recurrence_nth_mod and
// primes_into rows are read, then they reach the sample sizes of D2.3, D2.18, D2.20 and D1.16.
#[test]
fn fresh_sample_sizes() {
    fn rows_of<'a>(rows: &'a [Case], name: &'a str) -> impl Iterator<Item = &'a Case> + 'a {
        rows.iter().filter(move |c| c.function == name)
    }
    let fixture: Vec<(String, String)> = common::read()
        .into_iter()
        .map(|c| (c.function, c.args.join(";")))
        .collect();
    let rows = fresh();
    let mut pairs: Vec<String> = rows_of(&rows, "binomial")
        .map(|c| c.args.join(";"))
        .filter(|a| !fixture.contains(&("binomial".to_string(), a.clone())))
        .collect();
    pairs.sort();
    pairs.dedup();
    assert!(
        pairs.len() >= 20,
        "D2.3: {} fresh binomial pairs",
        pairs.len()
    );
    let half = 1_u64 << 63;
    assert!(
        rows_of(&rows, "berlekamp_massey").any(|c| {
            let p: u64 = c.arg(1);
            p > half && is_prime(p)
        }),
        "D2.18: no berlekamp_massey row with a prime p above 2^63"
    );
    assert!(
        rows_of(&rows, "linear_recurrence_nth_mod").any(|c| !is_prime(c.arg(3))),
        "D2.20: no linear_recurrence_nth_mod row with a non-prime p"
    );
    assert!(
        rows_of(&rows, "linear_recurrence_nth_mod").any(|c| c.arg::<u64>(2) > half),
        "D2.20: no linear_recurrence_nth_mod row with n above 2^63"
    );
    assert!(
        rows_of(&rows, "primes_into").any(|c| c.arg::<usize>(0) >= 100_000 && c.error == "-"),
        "D1.16: no prime prefix of 100000 terms"
    );
}

// Given oracle width limits, when sampling is checked, then fresh neighbours surround each limit.
#[test]
fn fresh_width_boundary_neighbours() {
    let fixture = common::read();
    let samples = fresh();
    for name in [
        "fibonacci",
        "lucas",
        "bell",
        "catalan",
        "factorial",
        "double_factorial",
        "subfactorial",
    ] {
        for limit in [u128::from(u64::MAX), u128::MAX] {
            let edge = fixture
                .iter()
                .chain(&samples)
                .filter(|c| c.function == name && c.error == "-" && !above(&c.o, limit))
                .map(|c| c.arg::<u32>(0))
                .max()
                .expect("successful oracle boundary");
            for n in edge - 1..=edge + 2 {
                let matches = |c: &&Case| c.function == name && c.arg::<u32>(0) == n;
                if !fixture.iter().any(|c| matches(&c)) {
                    assert!(
                        samples.iter().any(|c| matches(&c)),
                        "{name}: missing fresh neighbour {n} for limit {limit}"
                    );
                }
            }
        }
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

#[track_caller]
fn invalid<R>(r: Result<R, Error>, want: &str) {
    match r.err().expect("expected InvalidInput, got Ok") {
        Error::InvalidInput { name, .. } => assert_eq!(name, want),
        e => panic!("expected InvalidInput {want}, got {e:?}"),
    }
}

#[track_caller]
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

/// D3.20, D3.22: Given an empty input, each of the four transforms and both Euler
/// transforms return `Ok(())` with empty or longer buffers, and leave `out` as it was.
#[test]
fn empty_input_of_every_transform_is_ok() {
    let four: [Transform; 4] = [
        binomial_transform,
        inverse_binomial_transform,
        mobius_transform,
        inverse_mobius_transform,
    ];
    for f in four {
        assert_eq!(f(&[], &mut []), Ok(()));
        let mut out = [7_i128; 3];
        assert_eq!(f(&[], &mut out), Ok(()));
        assert_eq!(out, [7; 3]);
    }
    let pair: [Euler; 2] = [euler_transform, inverse_euler_transform];
    for f in pair {
        assert_eq!(f(&[], &mut [], &mut []), Ok(()));
        let mut out = [7_i128; 2];
        assert_eq!(f(&[], &mut out, &mut [0; 2]), Ok(()));
        assert_eq!(out, [7; 2]);
    }
}

/// D3.20: Given an input of length n, each transform rejects every `out` shorter than n
/// with `InvalidInput out` and accepts length n.
#[test]
fn transform_out_length_boundary() {
    let four: [Transform; 4] = [
        binomial_transform,
        inverse_binomial_transform,
        mobius_transform,
        inverse_mobius_transform,
    ];
    let a = [1_i128; 5];
    for f in four {
        for short in 0..a.len() {
            invalid(f(&a, &mut vec![0; short]), "out");
        }
        assert_eq!(f(&a, &mut [0; 5]), Ok(()));
        assert_eq!(f(&a, &mut [0; 6]), Ok(()));
    }
}

/// D3.22: Given every pair of `out` and `work` lengths from 0 to n + 1 for an input of
/// length n, both Euler transforms give `InvalidInput out` when `out` is short (checked
/// first), else `InvalidInput work` when `work` is short, else `Ok`.
#[test]
fn euler_out_and_work_length_permutations() {
    let pair: [Euler; 2] = [euler_transform, inverse_euler_transform];
    let a = [1_i128; 4];
    for f in pair {
        for o in 0..=a.len() + 1 {
            for w in 0..=a.len() + 1 {
                let got = f(&a, &mut vec![0; o], &mut vec![0; w]);
                if o < a.len() {
                    invalid(got, "out");
                } else if w < a.len() {
                    invalid(got, "work");
                } else {
                    assert_eq!(got, Ok(()), "out {o} work {w}");
                }
            }
        }
    }
}

/// D3.23, D3.25: Given n terms, `berlekamp_massey` needs `out` of n and `work` of 2 n + 2,
/// also for n = 0; one entry less gives the named `InvalidInput`.
#[test]
fn berlekamp_massey_boundary_lengths() {
    for n in 0..=4_usize {
        let seq = vec![1_u64; n];
        for o in 0..=n + 1 {
            for w in 0..=2 * n + 3 {
                let got = berlekamp_massey(&seq, 7, &mut vec![0; o], &mut vec![0; w]);
                if o < n {
                    invalid(got, "out");
                } else if w < 2 * n + 2 {
                    invalid(got, "work");
                } else {
                    assert!(got.is_ok(), "n {n} out {o} work {w}: {got:?}");
                }
            }
        }
    }
    assert_eq!(berlekamp_massey(&[], 2, &mut [], &mut [0; 2]), Ok(0));
    assert_eq!(
        berlekamp_massey(&[0; 5], 3, &mut [0; 5], &mut [0; 12]),
        Ok(0)
    );
    assert_eq!(berlekamp_massey(&[1], 3, &mut [0; 1], &mut [0; 4]), Ok(1));
    let big = 18_446_744_073_709_551_557_u64;
    assert_eq!(
        berlekamp_massey(&[big - 1], big, &mut [0; 1], &mut [0; 4]),
        Ok(1)
    );
}

/// D3.29: Given n terms, `guess_linear_recurrence` needs `out` of n and `work` of 5 n + 2,
/// also for n = 0; one entry less gives the named `InvalidInput`, `out` first.
#[test]
fn guess_buffer_sizes() {
    for n in 0..=4_usize {
        let seq = vec![1_i128; n];
        for o in 0..=n + 1 {
            for w in [0, 5 * n + 1, 5 * n + 2, 5 * n + 3] {
                let got = guess_linear_recurrence(&seq, &mut vec![0; o], &mut vec![0; w]);
                if o < n {
                    invalid(got, "out");
                } else if w < 5 * n + 2 {
                    invalid(got, "work");
                } else {
                    assert!(got.is_ok(), "n {n} out {o} work {w}: {got:?}");
                }
            }
        }
    }
}

/// D3.32: Given two invalid arguments, the first in the documented order is reported.
#[test]
fn error_order_for_each_invalid_pair() {
    // berlekamp_massey: p, seq, out, work.
    let mut w = [0_u64; 10];
    invalid(berlekamp_massey(&[1, 9], 4, &mut [0; 2], &mut w), "p");
    invalid(berlekamp_massey(&[1, 2], 4, &mut [0; 1], &mut w), "p");
    invalid(berlekamp_massey(&[1, 2], 4, &mut [0; 2], &mut []), "p");
    invalid(berlekamp_massey(&[1, 9], 5, &mut [0; 1], &mut w), "seq");
    invalid(berlekamp_massey(&[1, 9], 5, &mut [0; 2], &mut []), "seq");
    invalid(berlekamp_massey(&[1, 2], 5, &mut [], &mut []), "out");
    // binomial transforms: a (more than 128 terms), then out.
    let long = vec![1_i128; 129];
    invalid(binomial_transform(&long, &mut [0; 1]), "a");
    invalid(inverse_binomial_transform(&long, &mut [0; 1]), "a");
    // guess: out, then work.
    invalid(guess_linear_recurrence(&[1, 2], &mut [], &mut []), "out");
    // InvalidInput before Overflow: the same input overflows with full buffers.
    let huge = [i128::MAX; 4];
    let four: [Transform; 4] = [
        binomial_transform,
        inverse_binomial_transform,
        mobius_transform,
        inverse_mobius_transform,
    ];
    let wide = [i128::MAX, i128::MIN, i128::MAX, i128::MIN];
    for f in four {
        let over = [huge, wide]
            .into_iter()
            .find(|x| f(x, &mut [0; 4]).is_err())
            .expect("an overflowing input");
        overflow(f(&over, &mut [0; 4]));
        invalid(f(&over, &mut [0; 3]), "out");
    }
    let pair: [Euler; 2] = [euler_transform, inverse_euler_transform];
    for f in pair {
        overflow(f(&huge, &mut [0; 4], &mut [0; 4]));
        invalid(f(&huge, &mut [0; 3], &mut [0; 4]), "out");
        invalid(f(&huge, &mut [0; 4], &mut [0; 3]), "work");
    }
    overflow(linear_recurrence_nth(&[2], &[1], 128, &mut [0; 1]));
    invalid(linear_recurrence_nth(&[2], &[1], 128, &mut []), "work");
    let terms = [i128::MAX - 3, i128::MAX - 2, i128::MAX - 1, i128::MAX];
    overflow(guess_linear_recurrence(&terms, &mut [0; 4], &mut [0; 22]));
    invalid(
        guess_linear_recurrence(&terms, &mut [0; 3], &mut [0; 22]),
        "out",
    );
    invalid(
        guess_linear_recurrence(&terms, &mut [0; 4], &mut [0; 21]),
        "work",
    );
    // Overflow of a single value: divisor_sigma n = 0 is InvalidInput before any sum.
    invalid(divisor_sigma::<u64>(64, 0), "n");
    overflow(divisor_sigma::<u64>(64, 2));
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

/// Given open findings, when the report footer is read, then it gives their lowest grade.
#[test]
fn report_grade_equals_lowest_open_finding() {
    let report = include_str!("../docs/sverif/report.md");
    let grades = ["A", "B", "C", "D", "F"];
    let worst = report
        .lines()
        .filter(|line| line.starts_with('F') && line.contains(" — open (grade "))
        .map(|line| {
            let grade = line.split(" — open (grade ").nth(1).unwrap();
            let grade = grade.split(')').next().unwrap();
            grades.iter().position(|g| *g == grade).unwrap()
        })
        .max()
        .unwrap_or(0);
    let footer: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(footer[1], grades[worst]);
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        if line.contains("| no |") || line.contains("| SKIPPED |") {
            assert!(
                worst > 0,
                "unchecked statement without an open finding: {line}"
            );
        }
    }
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

/// D4.1: Given fresh indices, the three Fibonacci/Lucas identities hold.
#[test]
fn property_fibonacci_lucas() {
    for n in (3..=89).step_by(3) {
        let f = |i| fibonacci::<u128>(i).unwrap();
        assert_eq!(f(n + 2), f(n + 1) + f(n), "n={n}");
        assert_eq!(lucas::<u128>(n).unwrap(), f(n - 1) + f(n + 1));
        assert_eq!(f(2 * n), f(n) * lucas::<u128>(n).unwrap());
        assert_eq!(fibonacci_index(f(n)), Some(n));
    }
    // D4.8: membership chooses the smallest index for the duplicated value 1.
    assert_eq!(fibonacci_index(fibonacci::<u128>(2).unwrap()), Some(1));
}

/// D4.2 to D4.6 and D2.5: Given new rows, exact combinatorial identities hold.
#[test]
fn property_combinatorial_rows() {
    for n in 1_u32..=24 {
        let mut row_sum = 0;
        for k in 0..=n {
            let choose = binomial::<u128>(u64::from(n), u64::from(k)).unwrap();
            assert_eq!(
                choose,
                binomial::<u128>(u64::from(n), u64::from(n - k)).unwrap()
            );
            if k > 0 {
                assert_eq!(
                    choose,
                    binomial::<u128>(u64::from(n - 1), u64::from(k - 1)).unwrap()
                        + binomial::<u128>(u64::from(n - 1), u64::from(k)).unwrap()
                );
            }
            row_sum += choose;
        }
        assert_eq!(row_sum, 1_u128 << n);
        assert_eq!(
            catalan::<u128>(n).unwrap(),
            binomial::<u128>(2 * u64::from(n), u64::from(n)).unwrap()
                - binomial::<u128>(2 * u64::from(n), u64::from(n + 1)).unwrap()
        );
        let bell_sum: u128 = (0..=n)
            .map(|k| {
                binomial::<u128>(u64::from(n), u64::from(k)).unwrap() * bell::<u128>(k).unwrap()
            })
            .sum();
        assert_eq!(bell::<u128>(n + 1).unwrap(), bell_sum);
    }
}

/// D4.4, D4.5 and D2.5: Stirling row sums, recurrences and domain edges.
#[test]
fn property_stirling_rows() {
    for n in 1_u32..=24 {
        assert_eq!(
            (0..=n)
                .map(|k| stirling2::<u128>(n, k).unwrap())
                .sum::<u128>(),
            bell::<u128>(n).unwrap()
        );
        assert_eq!(
            (0..=n)
                .map(|k| stirling1::<u128>(n, k).unwrap())
                .sum::<u128>(),
            factorial::<u128>(n).unwrap()
        );
        for k in 1..=n + 1 {
            assert_eq!(
                stirling2::<u128>(n, k).unwrap(),
                u128::from(k) * stirling2::<u128>(n - 1, k).unwrap()
                    + stirling2::<u128>(n - 1, k - 1).unwrap()
            );
            assert_eq!(
                stirling1::<u128>(n, k).unwrap(),
                u128::from(n - 1) * stirling1::<u128>(n - 1, k).unwrap()
                    + stirling1::<u128>(n - 1, k - 1).unwrap()
            );
        }
    }
    for n in [0, 1, 7, 19, 53, 137] {
        for s in [stirling1::<u128>, stirling2::<u128>] {
            assert_eq!(s(n, 0), Ok(u128::from(n == 0)));
            assert_eq!(s(n, n + 1), Ok(0));
            assert_eq!(s(n, n + 7), Ok(0));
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
    assert!(files.len() > 10);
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

/// D4.6: Factorial and derangement recurrences and the binomial identity.
#[test]
fn property_factorial_identities() {
    for n in 1_u32..=24 {
        assert_eq!(
            factorial::<u128>(n).unwrap(),
            u128::from(n) * factorial::<u128>(n - 1).unwrap()
        );
        if n >= 2 {
            assert_eq!(
                double_factorial::<u128>(n).unwrap(),
                u128::from(n) * double_factorial::<u128>(n - 2).unwrap()
            );
        }
        let previous = u128::from(n) * subfactorial::<u128>(n - 1).unwrap();
        assert_eq!(
            subfactorial::<u128>(n).unwrap(),
            if n % 2 == 0 {
                previous + 1
            } else {
                previous - 1
            }
        );
        assert_eq!(
            (0..=n)
                .map(|k| binomial::<u128>(u64::from(n), u64::from(k)).unwrap()
                    * subfactorial::<u128>(k).unwrap())
                .sum::<u128>(),
            factorial::<u128>(n).unwrap()
        );
    }
}

/// D4.7, D4.8: Given new members and gaps, polygonal identities and membership agree.
#[test]
fn property_polygonal_membership() {
    for n in [11_u64, 29, 67, 113, 257, 1021] {
        assert_eq!(
            polygonal::<u128>(3, n),
            Ok(u128::from(n) * u128::from(n + 1) / 2)
        );
        assert_eq!(polygonal::<u128>(4, n), Ok(u128::from(n).pow(2)));
        for s in [3, 4, 7, 13, 31] {
            let value = polygonal::<u64>(s, n).unwrap();
            assert_eq!(polygonal_index(s, value), Ok(Some(n)));
            assert_eq!(polygonal_index(s, value + 1), Ok(None));
            assert_eq!(
                polygonal::<u64>(s, n + 1).unwrap() - value,
                u64::from(s - 2) * n + 1
            );
        }
    }
}

/// D4.9: Given a fresh prefix, pentagonal recurrence and odd-parts identity hold.
#[test]
fn property_partition_identities() {
    let mut p = [0_u128; 173];
    let mut q = [0_u128; 173];
    partitions_into(&mut p).unwrap();
    distinct_partitions_into(&mut q).unwrap();
    let mut odd = [0_u128; 173];
    odd[0] = 1;
    for part in (1..odd.len()).step_by(2) {
        for n in part..odd.len() {
            odd[n] += odd[n - part];
        }
    }
    assert_eq!(q, odd);
    for n in 1..p.len() {
        let mut sum = 0_i128;
        for k in 1..=n {
            for offset in [k * (3 * k - 1) / 2, k * (3 * k + 1) / 2] {
                if offset <= n {
                    let term = i128::try_from(p[n - offset]).unwrap();
                    sum += if k % 2 == 1 { term } else { -term };
                }
            }
        }
        assert_eq!(p[n], u128::try_from(sum).unwrap());
        assert!(p[n] >= p[n - 1]);
        assert!(q[n] <= p[n]);
    }
}

fn gcd_test(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// D4.10 to D4.13, D2.14: Given fresh integers, prime and divisor identities hold.
#[test]
fn property_prime_and_arithmetic_identities() {
    let mut primes = [0_u64; 311];
    primes_into(&mut primes);
    assert!(primes.windows(2).all(|w| w[0] < w[1]));
    for (i, &p) in primes.iter().enumerate() {
        assert!(p > u64::try_from(i + 1).unwrap());
        assert_eq!(nth_prime(u32::try_from(i + 1).unwrap()), Ok(p));
        assert_eq!(totient(p), Ok(p - 1));
    }
    for n in (17_u64..=613).step_by(7) {
        let next = next_prime(n).unwrap();
        assert!(next > n && is_prime(next));
        assert!((n + 1..next).all(|v| !is_prime(v)));
        assert!(next_prime(prev_prime(n).unwrap()).unwrap() >= n);
        assert!(prev_prime(next).unwrap() <= n);
    }
}

/// D4.11 to D4.13, D2.14: Divisor sums, signs and multiplicativity.
#[test]
fn property_arithmetic_identities() {
    for n in (17_u64..=613).step_by(7) {
        let divisors: Vec<_> = (1..=n).filter(|d| n % d == 0).collect();
        assert_eq!(
            divisors.iter().map(|&d| totient(d).unwrap()).sum::<u64>(),
            n
        );
        assert_eq!(
            divisors
                .iter()
                .map(|&d| i64::from(mobius(d).unwrap()))
                .sum::<i64>(),
            0
        );
        assert_eq!(divisor_sigma::<u64>(0, n), divisor_count(n));
        for k in 0..=3 {
            assert_eq!(
                divisor_sigma::<u64>(k, n).map(u128::from),
                divisor_sigma::<u128>(k, n)
            );
        }
        assert_eq!(divisor_sigma::<u64>(1, n), Ok(divisors.iter().sum()));
        let square = (2..=n).any(|d| d <= n / d && n % (d * d) == 0);
        assert_eq!(mobius(n).unwrap() == 0, square);
        if !square {
            assert_eq!(
                mobius(n).unwrap(),
                if omega(n).unwrap() % 2 == 0 { 1 } else { -1 }
            );
        }
        assert!(omega(n).unwrap() <= big_omega(n).unwrap());
    }
    assert_eq!(totient(1), Ok(1));
    assert_eq!(mobius(1), Ok(1));
}

/// D4.11: Coprime multiplicativity and complete additivity of big omega.
#[test]
fn property_arithmetic_multiplicativity() {
    for n in (17_u64..=613).step_by(7) {
        for m in [9, 25, 49, 121] {
            assert_eq!(
                big_omega(m * n).unwrap(),
                big_omega(m).unwrap() + big_omega(n).unwrap()
            );
            if gcd_test(m, n) != 1 {
                continue;
            }
            assert_eq!(
                totient(m * n).unwrap(),
                totient(m).unwrap() * totient(n).unwrap()
            );
            assert_eq!(
                mobius(m * n).unwrap(),
                mobius(m).unwrap() * mobius(n).unwrap()
            );
            assert_eq!(
                divisor_count(m * n).unwrap(),
                divisor_count(m).unwrap() * divisor_count(n).unwrap()
            );
            assert_eq!(omega(m * n).unwrap(), omega(m).unwrap() + omega(n).unwrap());
            for k in 0..=3 {
                assert_eq!(
                    divisor_sigma::<u128>(k, m * n).unwrap(),
                    divisor_sigma::<u128>(k, m).unwrap() * divisor_sigma::<u128>(k, n).unwrap()
                );
            }
        }
    }
    assert_eq!(totient(1), Ok(1));
    assert_eq!(mobius(1), Ok(1));
}

fn apply_transform(f: Transform, a: &[i128]) -> Vec<i128> {
    let mut out = vec![0; a.len()];
    f(a, &mut out).unwrap();
    out
}

fn apply_euler(f: Euler, a: &[i128]) -> Vec<i128> {
    let mut out = vec![0; a.len()];
    f(a, &mut out, &mut vec![0; a.len()]).unwrap();
    out
}

/// D4.14 to D4.18: Given new signed sequences, inverse pairs and linearity hold.
#[test]
fn property_transform_round_trips_and_linearity() {
    let pairs: [(Transform, Transform); 2] = [
        (binomial_transform, inverse_binomial_transform),
        (mobius_transform, inverse_mobius_transform),
    ];
    for len in [0, 1, 13, 27, 41] {
        let a: Vec<i128> = (0..len)
            .map(|i| (i128::from(i) * 17 + 11) % 23 - 11)
            .collect();
        let b: Vec<i128> = (0..len)
            .map(|i| (i128::from(i).pow(2) + 7) % 19 - 9)
            .collect();
        for (f, g) in pairs {
            assert_eq!(apply_transform(g, &apply_transform(f, &a)), a);
            assert_eq!(apply_transform(f, &apply_transform(g, &a)), a);
            for h in [f, g] {
                let mix: Vec<_> = a.iter().zip(&b).map(|(x, y)| 3 * x - 2 * y).collect();
                let expected: Vec<_> = apply_transform(h, &a)
                    .iter()
                    .zip(apply_transform(h, &b))
                    .map(|(x, y)| 3 * x - 2 * y)
                    .collect();
                assert_eq!(apply_transform(h, &mix), expected);
            }
        }
        assert_eq!(
            apply_euler(inverse_euler_transform, &apply_euler(euler_transform, &a)),
            a
        );
        assert_eq!(
            apply_euler(euler_transform, &apply_euler(inverse_euler_transform, &b)),
            b
        );
    }
    // The maximum length needs small intermediates: a last-position impulse suffices.
    let mut impulse = [0; 128];
    impulse[127] = -7;
    for (f, g) in pairs {
        assert_eq!(apply_transform(g, &apply_transform(f, &impulse)), impulse);
        assert_eq!(apply_transform(f, &apply_transform(g, &impulse)), impulse);
    }
    for constant in [-7, 1, 13] {
        let transformed = apply_transform(binomial_transform, &[constant; 97]);
        for (n, &term) in transformed.iter().enumerate() {
            assert_eq!(term, constant * (1_i128 << n));
        }
    }
}

fn direct_sequence(c: &[i128], init: &[i128], len: usize) -> Vec<i128> {
    let mut seq = init.to_vec();
    for i in init.len()..len {
        seq.push(c.iter().enumerate().map(|(j, &v)| v * seq[i - j - 1]).sum());
    }
    seq
}

/// D4.19 to D4.22: Given generated sequences, inference and nth-term routes agree.
#[test]
fn property_recurrence_inference_and_consistency() {
    for (c, init) in [
        (vec![3], vec![7]),
        (vec![2, -1], vec![3, 8]),
        (vec![1, 0, 1], vec![2, 5, 11]),
    ] {
        let seq = direct_sequence(&c, &init, 37);
        let mut guessed = vec![0; seq.len()];
        let order = guess_linear_recurrence(&seq, &mut guessed, &mut vec![0; 5 * seq.len() + 2])
            .unwrap()
            .unwrap();
        assert!(order <= c.len() && 2 * order <= seq.len());
        assert_eq!(
            direct_sequence(&guessed[..order], &seq[..order], seq.len()),
            seq
        );
        for p in [101_u64, 1009, 65_537] {
            let residues: Vec<_> = seq
                .iter()
                .map(|v| u64::try_from(v.rem_euclid(i128::from(p))).unwrap())
                .collect();
            let mut found = vec![0; seq.len()];
            let l = berlekamp_massey(&residues, p, &mut found, &mut vec![0; 2 * seq.len() + 2])
                .unwrap();
            // A nonsingular order-L Hankel matrix rules out every shorter
            // recurrence independently of the inference routine.
            let determinant = match c.len() {
                1 => seq[0],
                2 => seq[0] * seq[2] - seq[1] * seq[1],
                _ => {
                    seq[0] * (seq[2] * seq[4] - seq[3] * seq[3])
                        - seq[1] * (seq[1] * seq[4] - seq[2] * seq[3])
                        + seq[2] * (seq[1] * seq[3] - seq[2] * seq[2])
                }
            };
            assert_ne!(determinant.rem_euclid(i128::from(p)), 0);
            assert_eq!(l, c.len(), "c={c:?}, p={p}");
            assert!(2 * l <= seq.len());
            for i in l..seq.len() {
                let predicted = found[..l]
                    .iter()
                    .enumerate()
                    .map(|(j, &v)| u128::from(v) * u128::from(residues[i - j - 1]))
                    .sum::<u128>()
                    % u128::from(p);
                assert_eq!(predicted, u128::from(residues[i]));
            }
        }
        for p in [2_u64, 12, 101, 65_537] {
            let reduce = |v: &i128| u64::try_from(v.rem_euclid(i128::from(p))).unwrap();
            let cm: Vec<_> = c.iter().map(reduce).collect();
            let im: Vec<_> = init.iter().map(reduce).collect();
            for (n, &term) in seq.iter().enumerate() {
                let n = u64::try_from(n).unwrap();
                assert_eq!(
                    linear_recurrence_nth(&c, &init, n, &mut vec![0; c.len()]),
                    Ok(term)
                );
                assert_eq!(
                    linear_recurrence_nth_mod(&cm, &im, n, p, &mut vec![0; 4 * c.len()]),
                    Ok(reduce(&term))
                );
            }
        }
    }
    for n in [7_u32, 23, 51, 87, 133, 177] {
        assert_eq!(
            linear_recurrence_nth(&[1, 1], &[0, 1], u64::from(n), &mut [0; 2]),
            Ok(i128::try_from(fibonacci::<u128>(n).unwrap()).unwrap())
        );
        assert_eq!(
            linear_recurrence_nth(&[1, 1], &[2, 1], u64::from(n), &mut [0; 2]),
            Ok(i128::try_from(lucas::<u128>(n).unwrap()).unwrap())
        );
    }
}

/// D2.22: A terminal impulse precludes any recurrence with 2L <= len.
#[test]
fn property_guess_rejects_unexplained_terminal_term() {
    for len in [7, 18, 31, 46] {
        let mut seq = vec![0; len];
        seq[len - 1] = i128::try_from(len * 37 + 5).unwrap();
        assert_eq!(
            guess_linear_recurrence(&seq, &mut vec![0; len], &mut vec![0; 5 * len + 2]),
            Ok(None)
        );
    }
    // Unstructured bounded terms also exercise the rejection path without
    // overflow: each odd-length prefix has no accepted half-length recurrence.
    for seed in [17_i128, 53, 137, 401] {
        let mut state = seed;
        let seq: Vec<_> = (0..23)
            .map(|_| {
                state = (state * 48_271) % 2_147_483_647;
                state % 101 - 50
            })
            .collect();
        assert_eq!(
            guess_linear_recurrence(&seq, &mut [0; 23], &mut [0; 117]),
            Ok(None)
        );
    }
}

/// Independently written strong probable-prime oracle: the seven nonconsecutive
/// witnesses cover u64. The library uses twelve prime witnesses instead.
/// This test calls no crate arithmetic helper and reads no external source/data.
fn prime_oracle(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n % 2 == 0 {
        return n == 2;
    }
    let modulus = u128::from(n);
    let power = |mut base: u128, mut exponent: u64| {
        let mut result = 1;
        while exponent != 0 {
            if exponent % 2 != 0 {
                result = result * base % modulus;
            }
            base = base * base % modulus;
            exponent /= 2;
        }
        result
    };
    let twos = (n - 1).trailing_zeros();
    let odd = (n - 1) >> twos;
    [2_u64, 325, 9375, 28_178, 450_775, 9_780_504, 1_795_265_022]
        .into_iter()
        .all(|base| {
            if base % n == 0 {
                return true;
            }
            let mut residue = power(u128::from(base % n), odd);
            if residue == 1 || residue == modulus - 1 {
                return true;
            }
            for _ in 1..twos {
                residue = residue * residue % modulus;
                if residue == modulus - 1 {
                    return true;
                }
            }
            false
        })
}

/// D2.10: Given 250 distinct fresh points at each boundary, primality equals
/// an independent oracle; strong base-2 pseudoprimes are checked separately.
#[test]
fn property_thousand_boundary_primality_points() {
    let fixture: Vec<u64> = common::read()
        .iter()
        .filter(|c| c.function == "is_prime")
        .map(|c| c.arg(0))
        .collect();
    let mut seen = Vec::new();
    let mut prime_count = 0;
    for center in [1_u128 << 32, 1 << 53, 1 << 63, 1 << 64] {
        let mut count = 0;
        for i in 0_u128.. {
            // Odd stride permutes offsets: both parities occur, above and below
            // each interior boundary; the u64 boundary is approached from below.
            let offset = (i * 7919 + 104_729) % 1_000_003;
            let point = if center == 1_u128 << 64 || i % 2 == 0 {
                center - offset - 1
            } else {
                center + offset
            };
            let n = u64::try_from(point).unwrap();
            if fixture.contains(&n) || seen.contains(&n) {
                continue;
            }
            let expected = prime_oracle(n);
            assert_eq!(is_prime(n), expected, "n={n}");
            prime_count += usize::from(expected);
            seen.push(n);
            count += 1;
            if count == 250 {
                break;
            }
        }
    }
    assert_eq!(seen.len(), 1000);
    assert!(prime_count > 0 && prime_count < 1000);
    // Include known base-2 pseudoprimes; expected compositeness is proved
    // by the displayed factors, rather than copied oracle values.
    for (a, b) in [
        (23_u64, 89_u64),
        (151, 751 * 28_351),
        (149_491, 747_451 * 34_233_211),
    ] {
        assert!(a > 1 && b > 1);
        assert!(!is_prime(a * b));
        assert!(!prime_oracle(a * b));
    }
}

/// D4.23: Given each representable prefix, growth never decreases.
#[test]
fn property_monotonic_growth_to_overflow() {
    for f in [fibonacci::<u128>, factorial::<u128>] {
        let mut previous = 0;
        for n in 0..=187 {
            let Ok(value) = f(n) else {
                break;
            };
            assert!(value >= previous, "n={n}");
            previous = value;
        }
    }
    let mut p = vec![0_u128; 1459];
    partitions_into(&mut p).unwrap();
    assert!(p.windows(2).all(|w| w[0] <= w[1]));
    let mut primes = vec![0_u64; 4093];
    primes_into(&mut primes);
    assert!(primes.windows(2).all(|w| w[0] < w[1]));
}

/// D4.24: Given new arguments fitting u64, generic output widths agree.
#[test]
fn property_type_independence() {
    type Small = fn(u32) -> Result<u64, Error>;
    type Wide = fn(u32) -> Result<u128, Error>;
    let pairs: [(Small, Wide); 7] = [
        (fibonacci::<u64>, fibonacci::<u128>),
        (lucas::<u64>, lucas::<u128>),
        (catalan::<u64>, catalan::<u128>),
        (bell::<u64>, bell::<u128>),
        (factorial::<u64>, factorial::<u128>),
        (double_factorial::<u64>, double_factorial::<u128>),
        (subfactorial::<u64>, subfactorial::<u128>),
    ];
    for (small, wide) in pairs {
        let mut fits = 0;
        for n in 0..=94 {
            if let Ok(value) = small(n) {
                assert_eq!(wide(n), Ok(u128::from(value)));
                fits += 1;
            }
        }
        assert!(fits > 10);
    }
    for n in [7_u32, 13, 19] {
        for k in 0..=n + 1 {
            assert_eq!(
                binomial::<u64>(u64::from(n), u64::from(k)).map(u128::from),
                binomial::<u128>(u64::from(n), u64::from(k))
            );
            assert_eq!(
                stirling1::<u64>(n, k).map(u128::from),
                stirling1::<u128>(n, k)
            );
            assert_eq!(
                stirling2::<u64>(n, k).map(u128::from),
                stirling2::<u128>(n, k)
            );
        }
        for s in [3, 11, 37] {
            assert_eq!(
                polygonal::<u64>(s, u64::from(n)).map(u128::from),
                polygonal::<u128>(s, u64::from(n))
            );
            assert_eq!(
                pyramidal::<u64>(s, u64::from(n)).map(u128::from),
                pyramidal::<u128>(s, u64::from(n))
            );
        }
    }
    let mut small = [0_u64; 89];
    let mut wide = [0_u128; 89];
    fibonacci_into(&mut small).unwrap();
    fibonacci_into(&mut wide).unwrap();
    assert!(small.iter().zip(wide).all(|(&a, b)| u128::from(a) == b));
    for distinct in [false, true] {
        if distinct {
            distinct_partitions_into(&mut small).unwrap();
            distinct_partitions_into(&mut wide).unwrap();
        } else {
            partitions_into(&mut small).unwrap();
            partitions_into(&mut wide).unwrap();
        }
        assert!(small.iter().zip(wide).all(|(&a, b)| u128::from(a) == b));
    }
}

/// D7.6: every fixture row has the five columns; a value row has `o`; an error row has `o` and
/// `x` equal to `-` (the error column is the reason); a value row with `x` = `-` belongs to a
/// function where the header rule (route X only where sympy has the function or the row is
/// small) applies; every Overflow row is the header Overflow rule.
#[test]
fn fixture_rows_have_o_and_x_or_a_reason() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/values.tsv");
    let text = fs::read_to_string(path).unwrap();
    let header: Vec<&str> = text.lines().filter(|l| l.starts_with('#')).collect();
    assert!(
        header
            .iter()
            .any(|l| l.contains("x = route X (sympy) where it has the function, else -"))
    );
    assert!(
        header
            .iter()
            .any(|l| l.contains("Overflow (the value or a stated intermediate does not fit"))
    );
    let mut rows = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(rows.next(), Some("function\targs\terror\to\tx"));
    let mut count = 0_usize;
    for line in rows {
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 5, "{line:.80}");
        assert!(cols.iter().all(|c| !c.is_empty()), "{line:.80}");
        let (error, o, x) = (cols[2], cols[3], cols[4]);
        if error == "-" {
            assert_ne!(o, "-", "value row without route O: {line:.80}");
        } else {
            assert!(
                ["Overflow", "NoValue"].contains(&error) || error.starts_with("InvalidInput:"),
                "{line:.80}"
            );
            assert_eq!((o, x), ("-", "-"), "{line:.80}");
        }
        if x != "-" {
            assert_eq!(o, x, "routes O and X differ: {line:.80}");
        }
        count += 1;
    }
    assert!(count > 2000);
}

/// D7.8: the fixture holds rows where the C5 rule gives Overflow though the exact value fits
/// `i128`: an inverse binomial transform (exact value by a checked difference table) and an
/// exact recurrence `a(n) = 2 a(n-1) - a(n-2)` (exact value `init0 + n (init1 - init0)`).
#[test]
fn fixture_has_rule_overflow_where_exact_value_fits() {
    let cases = common::read();
    let mut transform_rows = 0;
    for c in cases
        .iter()
        .filter(|c| c.function == "inverse_binomial_transform" && c.error == "Overflow")
    {
        let a: Vec<i128> = c.list(0);
        // b(n) is the n-th forward difference of a at 0; checked steps never wrap.
        let mut row = a.clone();
        let mut exact = Vec::new();
        let mut fits = true;
        while let Some(&first) = row.first() {
            exact.push(first);
            let next: Option<Vec<i128>> = row.windows(2).map(|w| w[1].checked_sub(w[0])).collect();
            if let Some(n) = next {
                row = n;
            } else {
                fits = false;
                break;
            }
        }
        if fits {
            let mut out = vec![0_i128; c.arg(1)];
            overflow(inverse_binomial_transform(&a, &mut out));
            assert_eq!(exact.len(), a.len());
            transform_rows += 1;
        }
    }
    assert!(transform_rows > 0, "no inverse_binomial_transform rule row");
    let mut recurrence_rows = 0;
    for c in cases
        .iter()
        .filter(|c| c.function == "linear_recurrence_nth" && c.error == "Overflow")
    {
        let coeffs: Vec<i128> = c.list(0);
        let init: Vec<i128> = c.list(1);
        if coeffs != [2, -1] {
            continue;
        }
        let n: u64 = c.arg(2);
        let exact = init[1]
            .checked_sub(init[0])
            .and_then(|d| d.checked_mul(i128::from(n)))
            .and_then(|s| s.checked_add(init[0]));
        if exact.is_some() {
            overflow(linear_recurrence_nth(
                &coeffs,
                &init,
                n,
                &mut vec![0; c.arg(3)],
            ));
            recurrence_rows += 1;
        }
    }
    assert!(recurrence_rows > 0, "no linear_recurrence_nth rule row");
}

/// D7.10: each module test file `tests/<m>.rs` names every public function of `src/<m>.rs`,
/// and each test name in it has at least two words (snake case).
#[test]
fn module_test_files_name_their_functions() {
    let base = env!("CARGO_MANIFEST_DIR");
    let mut checked = 0;
    for e in fs::read_dir(format!("{base}/src")).unwrap() {
        let p = e.unwrap().path();
        // src/generated/ holds the tool-written number forms; the tool writes their tests.
        if p.is_dir() {
            continue;
        }
        let stem = p.file_stem().unwrap().to_str().unwrap().to_owned();
        let src = fs::read_to_string(&p).unwrap();
        let fns: Vec<&str> = src
            .lines()
            .filter_map(|l| l.strip_prefix("pub fn "))
            .map(|l| l.split(['<', '(']).next().unwrap())
            .collect();
        if fns.is_empty() {
            continue;
        }
        let test = fs::read_to_string(format!("{base}/tests/{stem}.rs"))
            .unwrap_or_else(|e| panic!("src/{stem}.rs has no tests/{stem}.rs: {e}"));
        for f in &fns {
            assert!(test.contains(f), "tests/{stem}.rs does not name {f}");
            checked += 1;
        }
        let lines: Vec<&str> = test.lines().collect();
        for w in lines.windows(2) {
            if w[0].trim() == "#[test]" {
                let name = w[1]
                    .trim()
                    .strip_prefix("fn ")
                    .unwrap()
                    .split('(')
                    .next()
                    .unwrap();
                assert!(name.contains('_'), "tests/{stem}.rs: {name}");
                assert_eq!(name, name.to_lowercase());
            }
        }
    }
    assert_eq!(checked, 52);
}

/// D3.6: Given a test-local Pascal triangle in checked u128 (None once a value leaves
/// u128), when binomial is called for 0 <= k <= n <= 140, then every value that fits the
/// type is returned and every other value is Overflow, in u64 and in u128.
#[test]
fn binomial_has_no_spurious_overflow() {
    let mut row: Vec<Option<u128>> = vec![Some(1)];
    for n in 0..=140_u64 {
        for (k, want) in row.iter().enumerate() {
            let k = k as u64;
            match want {
                Some(v) => assert_eq!(binomial::<u128>(n, k), Ok(*v), "C({n},{k}) u128"),
                None => overflow(binomial::<u128>(n, k)),
            }
            match want.and_then(|v| u64::try_from(v).ok()) {
                Some(v) => assert_eq!(binomial::<u64>(n, k), Ok(v), "C({n},{k}) u64"),
                None => overflow(binomial::<u64>(n, k)),
            }
        }
        let mut next = vec![Some(1_u128)];
        for w in row.windows(2) {
            next.push(w[0].zip(w[1]).and_then(|(a, b)| a.checked_add(b)));
        }
        next.push(Some(1));
        row = next;
    }
    assert!(binomial::<u64>(67, 33).is_ok());
    assert!(binomial::<u128>(130, 65).is_ok());
}

/// Test-local values of the arithmetic functions from a factorization: totient, mobius,
/// `divisor_count`, `sigma_1` (u128), `omega` and `big_omega`.
fn arithmetic_from_factors(f: &[(u64, u32)]) -> (u64, i8, u64, u128, u32, u32) {
    let (mut phi, mut tau, mut sigma) = (1_u128, 1_u64, 1_u128);
    let mut mu = 1_i8;
    for &(p, e) in f {
        let p = u128::from(p);
        phi *= (p - 1) * p.pow(e - 1);
        tau *= u64::from(e) + 1;
        sigma *= (0..=e).map(|i| p.pow(i)).sum::<u128>();
        mu = if e > 1 || mu == 0 { 0 } else { -mu };
    }
    let omega = u32::try_from(f.len()).unwrap();
    let big = f.iter().map(|&(_, e)| e).sum();
    (u64::try_from(phi).unwrap(), mu, tau, sigma, omega, big)
}

/// D3.17, D3.18: Given n = `u64::MAX` (factored by test-local trial division), the largest
/// prime below 2^64 and the largest prime square below 2^64 (both found with the test-local
/// `prime_oracle`), when the arithmetic functions run, then each equals the value computed
/// from the factorization, and `divisor_sigma` is Overflow exactly when the sum leaves the type.
#[test]
fn arithmetic_at_the_top_of_u64() {
    let mut n = u64::MAX;
    let mut max_factors = Vec::new();
    let mut d = 2_u64;
    while d * d <= n {
        let mut e = 0;
        while n % d == 0 {
            n /= d;
            e += 1;
        }
        if e > 0 {
            max_factors.push((d, e));
        }
        d += 1;
    }
    if n > 1 {
        max_factors.push((n, 1));
    }
    let p = (2..=u64::MAX).rev().find(|&m| prime_oracle(m)).unwrap();
    let q = (2..=u64::from(u32::MAX))
        .rev()
        .find(|&m| prime_oracle(m))
        .unwrap();
    let cases = [
        (u64::MAX, max_factors),
        (p, vec![(p, 1)]),
        (q * q, vec![(q, 2)]),
    ];
    for (n, f) in cases {
        let (phi, mu, tau, sigma, om, big) = arithmetic_from_factors(&f);
        assert_eq!(totient(n), Ok(phi), "totient {n}");
        assert_eq!(mobius(n), Ok(mu), "mobius {n}");
        assert_eq!(divisor_count(n), Ok(tau), "divisor_count {n}");
        assert_eq!(omega(n), Ok(om), "omega {n}");
        assert_eq!(big_omega(n), Ok(big), "big_omega {n}");
        assert_eq!(divisor_sigma::<u128>(1, n), Ok(sigma), "sigma {n}");
        match u64::try_from(sigma) {
            Ok(s) => assert_eq!(divisor_sigma::<u64>(1, n), Ok(s)),
            Err(_) => overflow(divisor_sigma::<u64>(1, n)),
        }
    }
    // D3.18: 1 + 2^k leaves u64 at k = 64 and u128 at k = 128; the sums that fit return.
    assert_eq!(divisor_sigma::<u64>(63, 2), Ok(1 + (1 << 63)));
    overflow(divisor_sigma::<u64>(64, 2));
    assert_eq!(divisor_sigma::<u128>(64, 2), Ok(1 + (1 << 64)));
    assert_eq!(divisor_sigma::<u128>(127, 2), Ok(1 + (1 << 127)));
    overflow(divisor_sigma::<u128>(128, 2));
}

/// D3.24: Given p = 2, p = 3 and the largest prime below 2^64 (found with `prime_oracle`),
/// and 8 terms of `a(n) = (p - 1) a(n-1) + a(n-2) mod p` from 1, 1 (products in u128), when
/// `berlekamp_massey` runs, then it gives length 2 and these two coefficients: no shorter
/// recurrence exists (`a(2) = 0` differs from `a(1)`) and 8 terms fix a length-2 recurrence.
#[test]
fn berlekamp_massey_at_small_and_largest_prime() {
    let big = (2..=u64::MAX).rev().find(|&m| prime_oracle(m)).unwrap();
    for p in [2, 3, big] {
        let c = [p - 1, 1];
        let mut seq = vec![1_u64, 1];
        for i in 2..8 {
            let v = (u128::from(c[0]) * u128::from(seq[i - 1]) + u128::from(seq[i - 2]))
                % u128::from(p);
            seq.push(u64::try_from(v).unwrap());
        }
        let mut out = [0_u64; 8];
        assert_eq!(
            berlekamp_massey(&seq, p, &mut out, &mut [0; 18]),
            Ok(2),
            "p {p}"
        );
        assert_eq!(out[..2], c, "p {p}");
    }
}

/// Given docs/sverif/report.md, when D7.9 and D7.11 are read, then each row is yes and names
/// its test or command.
#[test]
fn arith_probe_rows_are_yes() {
    let report = include_str!("../docs/sverif/report.md");
    for id in ["D7.9", "D7.11"] {
        let head = "| ".to_string() + id + " | yes |";
        assert!(report.lines().any(|l| l.starts_with(&head)), "{id}");
    }
    let d79 = report
        .lines()
        .find(|l| l.starts_with("| D7.9 |"))
        .unwrap_or("");
    assert!(d79.contains("cargo mutants") && d79.contains("53 mutants"));
}

/// Names of the parameters of `pub fn <name>` in the Rust sources, in order.
fn rust_params(name: &str) -> Vec<String> {
    let key = format!("pub fn {name}");
    for file in fs::read_dir("src").unwrap() {
        let path = file.unwrap().path();
        // src/generated/ holds the tool-written number forms, not the plain functions.
        if path.is_dir() {
            continue;
        }
        let text = fs::read_to_string(path).unwrap();
        let Some(at) = text.find(&key) else { continue };
        let rest = &text[at + key.len()..];
        if !(rest.starts_with('(') || rest.starts_with('<')) {
            continue;
        }
        let open = rest.find('(').unwrap();
        let mut depth = 0i32;
        let mut end = open;
        for (i, c) in rest[open..].char_indices() {
            match c {
                '(' | '<' | '[' => depth += 1,
                ')' | '>' | ']' => depth -= 1,
                _ => {}
            }
            if depth == 0 && c == ')' {
                end = open + i;
                break;
            }
        }
        let mut out = Vec::new();
        let mut depth = 0i32;
        let mut cur = String::new();
        for c in rest[open + 1..end].chars() {
            match c {
                '(' | '<' | '[' => depth += 1,
                ')' | '>' | ']' => depth -= 1,
                _ => {}
            }
            if c == ',' && depth == 0 {
                out.push(core::mem::take(&mut cur));
            } else {
                cur.push(c);
            }
        }
        out.push(cur);
        return out
            .iter()
            .filter_map(|p| p.split(':').next())
            .map(|p| p.trim().trim_start_matches("mut ").to_string())
            .filter(|p| !p.is_empty())
            .collect();
    }
    panic!("no pub fn {name}");
}

#[test]
fn python_stub_parameters_follow_rust_order() {
    let stub = include_str!("../python/pyrmathsequences/__init__.pyi");
    let mut checked = 0;
    for line in stub.lines() {
        let Some(rest) = line.strip_prefix("def ") else {
            continue;
        };
        let (name, tail) = rest.split_once('(').unwrap();
        let args = tail.split(')').next().unwrap();
        let py: Vec<&str> = args
            .split(',')
            .filter_map(|a| a.split(':').next())
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .collect();
        let rs = rust_params(name);
        let mut it = rs.iter();
        for p in &py {
            assert!(
                it.any(|r| r == p),
                "{name}: python `{p}` not in Rust order {rs:?}"
            );
        }
        checked += 1;
    }
    assert_eq!(checked, 43);
}
