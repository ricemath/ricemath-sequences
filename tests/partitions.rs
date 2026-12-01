//! Replay and independent identities for partition prefixes.
mod common;

use common::Report;
use ricemath_sequences::partitions::{distinct_partitions_into, partitions_into};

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
fn partitions_replay() {
    let r = common::replay("partitions_into", |c| {
        let mut out = vec![0_u64; c.arg(0)];
        partitions_into(&mut out).map(|()| out)
    });
    assert_eq!(r, report(9, 1, 2, 6));
    let r = common::replay("partitions_into", |c| {
        let mut out = vec![0_u128; c.arg(0)];
        partitions_into(&mut out).map(|()| out)
    });
    assert_eq!(r, report(9, 1, 0, 8));
}

#[test]
fn distinct_partitions_replay() {
    let r = common::replay("distinct_partitions_into", |c| {
        let mut out = vec![0_u64; c.arg(0)];
        distinct_partitions_into(&mut out).map(|()| out)
    });
    assert_eq!(r, report(9, 1, 2, 0));
    let r = common::replay("distinct_partitions_into", |c| {
        let mut out = vec![0_u128; c.arg(0)];
        distinct_partitions_into(&mut out).map(|()| out)
    });
    assert_eq!(r, report(9, 1, 0, 0));
}

/// Route P: the signed pentagonal recurrence independently checks the product.
#[test]
fn pentagonal_recurrence() {
    let mut p = [0_u128; 400];
    partitions_into(&mut p).unwrap();
    for n in 1..400 {
        let mut sum = 0_i128;
        for k in 1..=n {
            let a = k * (3 * k - 1) / 2;
            if a > n {
                break;
            }
            let sign = if k % 2 == 1 { 1 } else { -1 };
            sum += sign * i128::try_from(p[n - a]).unwrap();
            let b = k * (3 * k + 1) / 2;
            if b <= n {
                sum += sign * i128::try_from(p[n - b]).unwrap();
            }
        }
        assert_eq!(sum, i128::try_from(p[n]).unwrap(), "n={n}");
    }
}

/// Route P: odd-part coin change equals distinct-part partitions, bounded by p.
#[test]
fn odd_parts_and_order() {
    let mut p = [0_u128; 400];
    let mut q = [0_u128; 400];
    let mut odd = [0_u128; 400];
    partitions_into(&mut p).unwrap();
    distinct_partitions_into(&mut q).unwrap();
    odd[0] = 1;
    for k in (1..400).step_by(2) {
        for i in k..400 {
            odd[i] += odd[i - k];
        }
    }
    assert_eq!(q, odd);
    assert!(q.iter().zip(p).all(|(&a, b)| a <= b));
}

#[test]
fn prefixes_and_types_agree() {
    let mut wide = [0_u128; 417];
    let mut narrow = [0_u64; 417];
    partitions_into(&mut wide).unwrap();
    partitions_into(&mut narrow).unwrap();
    assert!(wide.iter().zip(narrow).all(|(&a, b)| a == u128::from(b)));
    for len in [0, 1, 2, 17, 100, 416] {
        let mut short = vec![99_u128; len];
        partitions_into(&mut short).unwrap();
        assert_eq!(short, wide[..len]);
    }
    distinct_partitions_into(&mut wide).unwrap();
    for len in [0, 1, 2, 17, 100, 416] {
        let mut short = vec![99_u128; len];
        distinct_partitions_into(&mut short).unwrap();
        assert_eq!(short, wide[..len]);
    }
}
