//! Replay of the fixture rows and the route P properties of the binomial and Moebius transforms.

mod common;

use common::Report;
use ricemath_sequences::Error;
use ricemath_sequences::transform::{
    binomial_transform, inverse_binomial_transform, inverse_mobius_transform, mobius_transform,
};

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

type Transform = fn(&[i128], &mut [i128]) -> Result<(), Error>;

fn replay_one(name: &str, f: Transform) -> Report {
    common::replay(name, |c| {
        let a: Vec<i128> = c.list(0);
        let mut out = vec![0_i128; c.arg(1)];
        f(&a, &mut out).map(|()| {
            out.truncate(a.len());
            out
        })
    })
}

#[test]
fn binomial_transform_replays() {
    let r = replay_one("binomial_transform", binomial_transform);
    assert_eq!(r, report(13, 5, 0, 0));
}

#[test]
fn inverse_binomial_transform_replays() {
    let r = replay_one("inverse_binomial_transform", inverse_binomial_transform);
    assert_eq!(r, report(13, 3, 0, 0));
}

#[test]
fn mobius_transform_replays() {
    let r = replay_one("mobius_transform", mobius_transform);
    assert_eq!(r, report(13, 1, 0, 0));
}

#[test]
fn inverse_mobius_transform_replays() {
    let r = replay_one("inverse_mobius_transform", inverse_mobius_transform);
    assert_eq!(r, report(13, 2, 0, 0));
}

fn round_trip(forward: Transform, backward: Transform, a: &[i128]) {
    let mut image = vec![0_i128; a.len()];
    forward(a, &mut image).unwrap();
    let mut back = vec![0_i128; a.len()];
    backward(&image, &mut back).unwrap();
    assert_eq!(back, a);
}

/// Route P: each inverse undoes its transform, on three sequences of 40 terms below 1000.
#[test]
fn inverses_undo_the_transforms() {
    let sequences = [
        (0..40).map(|i| i).collect::<Vec<i128>>(),
        (0..40)
            .map(|i| if i % 2 == 0 { i } else { -i })
            .collect::<Vec<i128>>(),
        (0..40).map(|i| (i * 23) % 997).collect::<Vec<i128>>(),
    ];
    for a in &sequences {
        assert_eq!(a.len(), 40);
        assert!(a.iter().all(|v| (-999..1000).contains(v)));
        round_trip(binomial_transform, inverse_binomial_transform, a);
        round_trip(mobius_transform, inverse_mobius_transform, a);
    }
}

/// Route P: the binomial transform of 30 ones is `2^n`.
#[test]
fn binomial_transform_of_ones_is_powers_of_two() {
    let a = [1_i128; 30];
    let mut out = [0_i128; 30];
    binomial_transform(&a, &mut out).unwrap();
    let mut power = 1_i128;
    for value in out {
        assert_eq!(value, power);
        power = power.checked_mul(2).unwrap();
    }
}

/// Route P: the Moebius transform of 30 ones is `[1, 0, 0, ...]`.
#[test]
fn mobius_transform_of_ones_is_one_then_zeros() {
    let a = [1_i128; 30];
    let mut out = [0_i128; 30];
    mobius_transform(&a, &mut out).unwrap();
    assert_eq!(out[0], 1);
    assert!(out[1..].iter().all(|v| *v == 0));
}

/// Route P: an `out` longer than `a` keeps its tail, including the empty input.
#[test]
fn a_longer_output_keeps_its_tail() {
    let tail = [i128::MAX, i128::MIN];
    let inputs: [&[i128]; 2] = [&[], &[3, -5, 8, 1]];
    let transforms: [Transform; 4] = [
        binomial_transform,
        inverse_binomial_transform,
        mobius_transform,
        inverse_mobius_transform,
    ];
    for a in inputs {
        for f in transforms {
            let mut exact = vec![0_i128; a.len()];
            f(a, &mut exact).unwrap();
            let mut out = vec![0_i128; a.len() + tail.len()];
            let tail_at = a.len();
            out[tail_at] = tail[0];
            out[tail_at + 1] = tail[1];
            f(a, &mut out).unwrap();
            assert_eq!(&out[..tail_at], exact.as_slice());
            assert_eq!(&out[tail_at..], &tail);
        }
    }
}
