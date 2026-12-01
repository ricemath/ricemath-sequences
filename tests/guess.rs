//! Replay and independent exact recurrence properties for integer guessing.
mod common;

use common::Report;
use ricemath_sequences::Error;
use ricemath_sequences::guess::guess_linear_recurrence;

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

fn reproduces(seq: &[i128], coefficients: &[i128]) {
    for n in coefficients.len()..seq.len() {
        let sum: i128 = coefficients
            .iter()
            .enumerate()
            .map(|(j, c)| c * seq[n - j - 1])
            .sum();
        assert_eq!(sum, seq[n]);
    }
}

#[test]
fn replay_and_fixture_reproduction() {
    let r = common::replay("guess_linear_recurrence", |c| {
        let seq: Vec<i128> = c.list(0);
        let mut out = vec![0_i128; c.arg(1)];
        let mut work = vec![0_u64; c.arg(2)];
        guess_linear_recurrence(&seq, &mut out, &mut work).map(|g| {
            g.map(|l| {
                reproduces(&seq, &out[..l]);
                (l, out[..l].to_vec())
            })
        })
    });
    assert_eq!(r, report(17, 3, 0, 12));
}

fn solve(seq: &[i128]) -> Option<Vec<i128>> {
    let mut out = vec![0; seq.len()];
    let mut work = vec![0; 5 * seq.len() + 2];
    guess_linear_recurrence(seq, &mut out, &mut work)
        .unwrap()
        .map(|l| {
            out.truncate(l);
            reproduces(seq, &out);
            out
        })
}

#[test]
fn known_orders_scaling_and_short_prefixes() {
    for coefficients in [&[-2][..], &[1, 1], &[2, -1, 1], &[1, 0, -1, 1]] {
        let order = coefficients.len();
        let mut seq = vec![0; order];
        seq[order - 1] = 1;
        for n in order..20 {
            seq.push(
                coefficients
                    .iter()
                    .enumerate()
                    .map(|(j, c)| c * seq[n - j - 1])
                    .sum(),
            );
        }
        assert_eq!(solve(&seq).as_deref(), Some(coefficients));
        let scaled: Vec<_> = seq.iter().map(|v| 3 * v).collect();
        assert_eq!(solve(&scaled).as_deref(), Some(coefficients));
        for length in 0..2 * order {
            if let Some(found) = solve(&seq[..length]) {
                assert!(found.len() < order);
            }
        }
    }
}

#[test]
fn crt_and_modular_degeneracies() {
    let coefficient = (1_i128 << 31) + 1;
    for c in [coefficient, -coefficient] {
        assert_eq!(solve(&[1, c, c * c, c * c * c]), Some(vec![c]));
    }
    let p1 = (1_i128 << 61) - 1;
    let p2 = (1_i128 << 31) - 1;
    assert_eq!(solve(&[p1; 4]), None);
    assert_eq!(solve(&[p2; 4]), None);
    assert_eq!(solve(&[p1 * p2; 4]), None);
    assert_eq!(solve(&[i128::MIN; 4]), Some(vec![1]));
    assert_eq!(solve(&[]), Some(vec![]));
    assert_eq!(solve(&[0; 4]), Some(vec![]));
}

#[test]
fn input_order_and_buffer_boundaries() {
    let mut out = [99; 5];
    let mut work = [99; 23];
    for (out_len, work_len, name) in [(3, 0, "out"), (4, 21, "work")] {
        assert!(matches!(
            guess_linear_recurrence(&[1, 1, 1, 1], &mut out[..out_len], &mut work[..work_len]),
            Err(Error::InvalidInput { name: found, .. }) if found == name
        ));
    }
    assert_eq!(
        guess_linear_recurrence(&[1; 4], &mut out, &mut work),
        Ok(Some(1))
    );
    assert_eq!(out[0], 1);
    assert!(matches!(
        guess_linear_recurrence(&[], &mut [], &mut [0]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}
