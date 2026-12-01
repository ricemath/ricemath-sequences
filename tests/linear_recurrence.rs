//! Tests of `linear_recurrence`: the replay of every fixture row (routes O and X) and the
//! route P properties (Fibonacci, exact against mod p, the shift, the period mod 2).

mod common;

use common::Report;
use ricemath_sequences::fibonacci::fibonacci;
use ricemath_sequences::linear_recurrence::{linear_recurrence_nth, linear_recurrence_nth_mod};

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
fn linear_recurrence_nth_replays() {
    let r = common::replay("linear_recurrence_nth", |c| {
        let mut work = vec![0_i128; c.arg(3)];
        linear_recurrence_nth(&c.list(0), &c.list(1), c.arg(2), &mut work)
    });
    assert_eq!(r, report(19, 5, 0, 12));
}

#[test]
fn linear_recurrence_nth_mod_replays() {
    let r = common::replay("linear_recurrence_nth_mod", |c| {
        let mut work = vec![0_u64; c.arg(4)];
        linear_recurrence_nth_mod(&c.list(0), &c.list(1), c.arg(2), c.arg(3), &mut work)
    });
    assert_eq!(r, report(13, 4, 0, 0));
}

/// Route P: coefficients `[1, 1]` and start `[0, 1]` are the Fibonacci numbers.
#[test]
fn exact_fibonacci_recurrence_matches_fibonacci() {
    for n in 0..=184_u32 {
        let mut work = [0_i128; 2];
        let got = linear_recurrence_nth(&[1, 1], &[0, 1], u64::from(n), &mut work).unwrap();
        let want = i128::try_from(fibonacci::<u128>(n).unwrap()).unwrap();
        assert_eq!(got, want, "n={n}");
    }
}

fn exact_matches_mod(coeffs: &[i128], init: &[i128], coeffs_mod: &[u64], init_mod: &[u64]) {
    let p = 1_000_000_007_u64;
    let modulus = i128::from(p);
    let mut exact_work = [0_i128; 4];
    let mut mod_work = [0_u64; 16];
    for n in 0..300_u64 {
        let exact = linear_recurrence_nth(coeffs, init, n, &mut exact_work).unwrap();
        let modular = linear_recurrence_nth_mod(coeffs_mod, init_mod, n, p, &mut mod_work).unwrap();
        let reduced = u64::try_from(exact.rem_euclid(modulus)).unwrap();
        assert_eq!(reduced, modular, "n={n} coeffs={coeffs:?}");
    }
}

/// Route P: the exact term mod `1_000_000_007` equals the mod form, orders 1 to 4.
#[test]
fn exact_form_mod_p_matches_the_mod_form() {
    exact_matches_mod(&[1], &[4], &[1], &[4]);
    exact_matches_mod(&[0, 1], &[8, 5], &[0, 1], &[8, 5]);
    exact_matches_mod(&[1, 0], &[4, 11], &[1, 0], &[4, 11]);
    exact_matches_mod(&[0, 0, 1], &[2, 7, 1], &[0, 0, 1], &[2, 7, 1]);
    exact_matches_mod(&[0, 0, 0, 1], &[9, 3, 6, 2], &[0, 0, 0, 1], &[9, 3, 6, 2]);
}

/// Route P: `a_(n+m)` equals the recurrence started at the terms `a_m, ..., a_(m+L-1)`.
#[test]
fn mod_form_shifts_with_the_start() {
    let coeffs = [1_u64, 1];
    let init = [0_u64, 1];
    let p = 1_000_000_007_u64;
    let mut work = [0_u64; 8];
    for m in [0_u64, 1, 2, 5, 17, 40] {
        let a0 = linear_recurrence_nth_mod(&coeffs, &init, m, p, &mut work).unwrap();
        let a1 = linear_recurrence_nth_mod(&coeffs, &init, m + 1, p, &mut work).unwrap();
        let shifted = [a0, a1];
        for n in [0_u64, 1, 2, 9, 30, 80] {
            let direct = linear_recurrence_nth_mod(&coeffs, &init, n + m, p, &mut work).unwrap();
            let moved = linear_recurrence_nth_mod(&coeffs, &shifted, n, p, &mut work).unwrap();
            assert_eq!(direct, moved, "n={n} m={m}");
        }
    }
}

fn fibonacci_mod_2(n: u64) -> u64 {
    let mut work = [0_u64; 8];
    linear_recurrence_nth_mod(&[1, 1], &[0, 1], n, 2, &mut work).unwrap()
}

/// Route P: the Fibonacci recurrence mod 2 has period 3 (`0, 1, 1`).
#[test]
fn fibonacci_mod_2_has_period_3() {
    assert_eq!(
        [fibonacci_mod_2(0), fibonacci_mod_2(1), fibonacci_mod_2(2)],
        [0, 1, 1]
    );
    for n in 0..24_u64 {
        assert_eq!(fibonacci_mod_2(n), fibonacci_mod_2(n % 3), "n={n}");
    }
}
