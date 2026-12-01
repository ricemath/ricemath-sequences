//! Fixture replay and independent properties of the Euler transform.
mod common;

use common::Report;
use ricemath_sequences::euler_transform::{euler_transform, inverse_euler_transform};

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
fn forward_replays() {
    let r = common::replay("euler_transform", |c| {
        let a: Vec<i128> = c.list(0);
        let mut out = vec![0; c.arg(1)];
        let mut work = vec![0; c.arg(2)];
        euler_transform(&a, &mut out, &mut work).map(|()| {
            out.truncate(a.len());
            out
        })
    });
    assert_eq!(r, report(11, 2, 0, 0));
}

#[test]
fn inverse_replays() {
    let r = common::replay("inverse_euler_transform", |c| {
        let a: Vec<i128> = c.list(0);
        let mut out = vec![0; c.arg(1)];
        let mut work = vec![0; c.arg(2)];
        inverse_euler_transform(&a, &mut out, &mut work).map(|()| {
            out.truncate(a.len());
            out
        })
    });
    assert_eq!(r, report(10, 4, 0, 0));
}

#[test]
fn inverse_recovers_signed_sequences() {
    for seed in 0..3_i128 {
        let a: Vec<_> = (0..25).map(|n| (n * n + seed * n + seed) % 7 - 3).collect();
        let mut b = [0; 25];
        let mut recovered = [0; 25];
        let mut work = [0; 25];
        euler_transform(&a, &mut b, &mut work).unwrap();
        inverse_euler_transform(&b, &mut recovered, &mut work).unwrap();
        assert_eq!(a, recovered);
    }
}

#[test]
fn transforms_match_partition_products() {
    for step in [1, 2] {
        let a: Vec<_> = (1..=50).map(|k| i128::from(k % step == 0)).collect();
        let mut partitions = [0_i128; 51];
        partitions[0] = 1;
        for part in (step..=50).step_by(step) {
            for n in part..=50 {
                partitions[n] += partitions[n - part];
            }
        }
        let mut out = [0; 50];
        euler_transform(&a, &mut out, &mut [0; 50]).unwrap();
        assert_eq!(out, partitions[1..]);
    }
    let mut a = [0; 50];
    a[0] = 1;
    let mut out = [0; 50];
    euler_transform(&a, &mut out, &mut [0; 50]).unwrap();
    assert_eq!(out, [1; 50]);
}
