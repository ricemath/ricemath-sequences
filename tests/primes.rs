//! Replay and property tests for prime sequences.
mod common;

use common::Report;
use ricemath_sequences::Error;
use ricemath_sequences::primes::{is_prime, next_prime, nth_prime, prev_prime, primes_into};

const fn report(
    rows: usize,
    error_rows: usize,
    type_overflow_rows: usize,
    x_rows: usize,
) -> Report {
    Report {
        rows,
        error_rows,
        type_overflow_rows,
        x_rows,
    }
}

#[test]
fn is_prime_replays() {
    let r = common::replay("is_prime", |c| Ok(is_prime(c.arg(0))));
    assert_eq!(r, report(215, 0, 0, 215));
}

#[test]
fn next_prime_replays() {
    let r = common::replay("next_prime", |c| next_prime(c.arg(0)));
    assert_eq!(r, report(11, 2, 0, 0));
}

#[test]
fn prev_prime_replays() {
    let r = common::replay("prev_prime", |c| prev_prime(c.arg(0)));
    assert_eq!(r, report(9, 3, 0, 0));
}

#[test]
fn nth_prime_replays() {
    let r = common::replay("nth_prime", |c| nth_prime(c.arg(0)));
    assert_eq!(r, report(8, 1, 0, 0));
}

#[test]
fn primes_into_replays() {
    let r = common::replay("primes_into", |c| {
        let mut out = vec![0_u64; c.arg(0)];
        primes_into(&mut out);
        Ok(out)
    });
    assert_eq!(r, report(4, 0, 0, 0));
}

#[test]
fn prefix_neighbors_and_terms_agree() {
    let mut out = [0_u64; 1000];
    primes_into(&mut out);
    for (k, &p) in (1_u32..).zip(&out) {
        assert_eq!(next_prime(p - 1), Ok(p));
        assert_eq!(prev_prime(p + 1), Ok(p));
        assert_eq!(nth_prime(k), Ok(p));
        assert!(p == 2 || p % 2 == 1);
        for &q in &out {
            assert!(!is_prime(p * q), "p={p}, q={q}");
        }
    }
}

#[test]
fn boundaries_are_exact() {
    let last = 18_446_744_073_709_551_557;
    assert_eq!(next_prime(last - 1), Ok(last));
    for n in [last, u64::MAX] {
        assert!(matches!(next_prime(n), Err(Error::Overflow { .. })));
    }
    for n in [0, 1, 2] {
        assert!(matches!(prev_prime(n), Err(Error::NoValue { .. })));
    }
    assert!(matches!(
        nth_prime(0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}

/// `prime_count` has its own checks in `tests/named_numbers.rs`; this test names it and its work
/// length with the definition for x = 100.
#[test]
fn prime_count_first_values() {
    use ricemath_sequences::primes::{prime_count, prime_count_work_len};
    let mut work = [0u64; 22];
    assert_eq!(prime_count_work_len(100), 22);
    assert_eq!(prime_count(100, &mut work), Ok(25));
}
