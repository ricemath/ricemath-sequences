//! Replay and independent recurrence properties over prime fields.
mod common;

use common::Report;
use ricemath_sequences::Error;
use ricemath_sequences::berlekamp_massey::berlekamp_massey;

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

fn reproduces(seq: &[u64], p: u64, coefficients: &[u64]) {
    for n in coefficients.len()..seq.len() {
        let sum = coefficients.iter().enumerate().fold(0_u128, |sum, (j, c)| {
            (sum + u128::from(*c) * u128::from(seq[n - j - 1])) % u128::from(p)
        });
        assert_eq!(sum, u128::from(seq[n]));
    }
}

#[test]
fn replay_and_fixture_reproduction() {
    let r = common::replay("berlekamp_massey", |c| {
        let seq: Vec<u64> = c.list(0);
        let p = c.arg(1);
        let mut out = vec![0; c.arg(2)];
        let mut work = vec![0; c.arg(3)];
        berlekamp_massey(&seq, p, &mut out, &mut work).map(|l| {
            reproduces(&seq, p, &out[..l]);
            (l, out[..l].to_vec())
        })
    });
    assert_eq!(r, report(13, 4, 0, 0));
}

fn solve(seq: &[u64], p: u64) -> Vec<u64> {
    let mut out = vec![0; seq.len()];
    let mut work = vec![0; 2 * seq.len() + 2];
    let l = berlekamp_massey(seq, p, &mut out, &mut work).unwrap();
    out.truncate(l);
    reproduces(seq, p, &out);
    out
}

#[test]
fn known_recurrences_and_lcg() {
    let mut fib = vec![0_u64, 1];
    for n in 2..30 {
        fib.push((fib[n - 1] + fib[n - 2]) % 1_000_000_007);
    }
    assert_eq!(solve(&fib, 1_000_000_007), [1, 1]);
    let powers: Vec<_> = (0..20)
        .scan(1_u64, |x, _| {
            let v = *x;
            *x = *x * 2 % 101;
            Some(v)
        })
        .collect();
    assert_eq!(solve(&powers, 101), [2]);
    assert_eq!(solve(&[0; 20], 2), Vec::<u64>::new());
    assert_eq!(solve(&[], 2), Vec::<u64>::new());
    let random: Vec<_> = (0..20)
        .scan(7_u64, |x, _| {
            *x = (*x * 17 + 13) % 97;
            Some(*x)
        })
        .collect();
    assert!(solve(&random, 97).len() <= 10);
    // Exercise modular addition and subtraction near the u64 boundary.
    let p = 18_446_744_073_709_551_557;
    assert_eq!(solve(&[p - 1, 1, p - 1, 1], p), [p - 1]);
    assert_eq!(solve(&[0, 0, 1], 2).len(), 3);
}

#[test]
fn input_check_order_and_buffers() {
    let mut out = [0; 2];
    let mut work = [0; 6];
    for (seq, p, out_len, work_len, name) in [
        (&[2, 0][..], 4, 0, 0, "p"),
        (&[2, 0][..], 2, 0, 0, "seq"),
        (&[1, 0][..], 2, 1, 0, "out"),
        (&[1, 0][..], 2, 2, 5, "work"),
        (&[][..], 2, 0, 1, "work"),
    ] {
        assert!(
            matches!(berlekamp_massey(seq, p, &mut out[..out_len], &mut work[..work_len]),
            Err(Error::InvalidInput { name: found, .. }) if found == name)
        );
    }
}
