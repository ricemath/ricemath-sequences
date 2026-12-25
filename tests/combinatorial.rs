//! Replay and identity checks for combinatorial numbers.
mod common;

use common::Report;
use ricemath_sequences::combinatorial::{bell, binomial, catalan, stirling1, stirling2};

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
fn binomial_replays_u64() {
    assert_eq!(
        common::replay("binomial", |c| binomial::<u64>(c.arg(0), c.arg(1))),
        report(127, 2, 11, 114)
    );
}

#[test]
fn binomial_replays_u128() {
    assert_eq!(
        common::replay("binomial", |c| binomial::<u128>(c.arg(0), c.arg(1))),
        report(127, 2, 0, 125)
    );
}

#[test]
fn catalan_replays_u64() {
    assert_eq!(
        common::replay("catalan", |c| catalan::<u64>(c.arg(0))),
        report(83, 13, 33, 37)
    );
}

#[test]
fn catalan_replays_u128() {
    assert_eq!(
        common::replay("catalan", |c| catalan::<u128>(c.arg(0))),
        report(83, 13, 0, 70)
    );
}

#[test]
fn bell_replays_u64() {
    assert_eq!(
        common::replay("bell", |c| bell::<u64>(c.arg(0))),
        report(63, 20, 17, 26)
    );
}

#[test]
fn bell_replays_u128() {
    assert_eq!(
        common::replay("bell", |c| bell::<u128>(c.arg(0))),
        report(63, 20, 0, 43)
    );
}

#[test]
fn stirling2_replays_u64() {
    assert_eq!(
        common::replay("stirling2", |c| stirling2::<u64>(c.arg(0), c.arg(1))),
        report(128, 6, 5, 112)
    );
}

#[test]
fn stirling2_replays_u128() {
    assert_eq!(
        common::replay("stirling2", |c| stirling2::<u128>(c.arg(0), c.arg(1))),
        report(128, 6, 0, 117)
    );
}

#[test]
fn stirling1_replays_u64() {
    assert_eq!(
        common::replay("stirling1", |c| stirling1::<u64>(c.arg(0), c.arg(1))),
        report(128, 12, 4, 108)
    );
}

#[test]
fn stirling1_replays_u128() {
    assert_eq!(
        common::replay("stirling1", |c| stirling1::<u128>(c.arg(0), c.arg(1))),
        report(128, 12, 0, 112)
    );
}

#[test]
fn binomial_identities() {
    for n in 1..60 {
        for k in 0..=n {
            assert_eq!(binomial::<u128>(n, k), binomial(n, n - k));
            if k > 0 && k < n {
                assert_eq!(
                    binomial::<u128>(n, k).unwrap(),
                    binomial::<u128>(n - 1, k - 1).unwrap() + binomial::<u128>(n - 1, k).unwrap()
                );
            }
        }
    }
    for n in 0..120 {
        let sum: u128 = (0..=n).map(|k| binomial::<u128>(n, k).unwrap()).sum();
        assert_eq!(sum, 1_u128 << n);
    }
}

#[test]
fn bell_and_stirling_sums() {
    for n in 0..40 {
        let sum: u128 = (0..=n).map(|k| stirling2::<u128>(n, k).unwrap()).sum();
        assert_eq!(bell::<u128>(n), Ok(sum));
    }
    let mut factorial = 1;
    for n in 0..30 {
        if n > 0 {
            factorial *= u128::from(n);
        }
        let sum: u128 = (0..=n).map(|k| stirling1::<u128>(n, k).unwrap()).sum();
        assert_eq!(sum, factorial);
    }
}

#[test]
fn catalan_convolution() {
    for n in 0..30 {
        let sum: u128 = (0..=n)
            .map(|i| catalan::<u128>(i).unwrap() * catalan::<u128>(n - i).unwrap())
            .sum();
        assert_eq!(catalan::<u128>(n + 1), Ok(sum));
    }
}

#[test]
fn output_types_agree() {
    for n in 0..140 {
        for (small, large) in [
            (catalan::<u64>(n), catalan::<u128>(n)),
            (bell::<u64>(n), bell::<u128>(n)),
        ] {
            if let Ok(value) = small {
                assert_eq!(large, Ok(u128::from(value)));
            }
        }
        for k in 0..=n + 1 {
            for (small, large) in [
                (
                    binomial::<u64>(u64::from(n), u64::from(k)),
                    binomial::<u128>(u64::from(n), u64::from(k)),
                ),
                (stirling1::<u64>(n, k), stirling1::<u128>(n, k)),
                (stirling2::<u64>(n, k), stirling2::<u128>(n, k)),
            ] {
                if let Ok(value) = small {
                    assert_eq!(large, Ok(u128::from(value)));
                }
            }
        }
    }
}

/// The named numbers have their own checks in `tests/named_numbers.rs`; this test names each
/// function with one start value from the definition.
#[test]
fn named_numbers_first_values() {
    use ricemath_sequences::combinatorial::{
        bernoulli, genocchi, motzkin, schroeder_large, schroeder_small, zigzag, zigzag_work_len,
    };
    let mut work = [0u128; 40];
    assert_eq!(zigzag_work_len(4), 10);
    assert_eq!(motzkin::<u64>(5), Ok(21));
    assert_eq!(schroeder_large::<u64>(3), Ok(22));
    assert_eq!(schroeder_small::<u64>(3), Ok(11));
    assert_eq!(zigzag::<u64>(5, &mut work), Ok(16));
    assert_eq!(bernoulli(16, &mut work), Ok((-3617, 510)));
    assert_eq!(genocchi(8, &mut work), Ok(17));
}
