//! Replay and identity checks for combinatorial numbers.
mod common;

use common::Report;
use ricemath_sequences::combinatorial::{bell, binomial, catalan, stirling1, stirling2};

const fn report(rows: usize, error_rows: usize, type_overflow_rows: usize, x_rows: usize) -> Report {
    Report { rows, error_rows, type_overflow_rows, x_rows }
}

#[test]
fn binomial_replays_u64() {
    assert_eq!(common::replay("binomial", |c| binomial::<u64>(c.arg(0), c.arg(1))), report(127, 2, 11, 114));
}

#[test]
fn binomial_replays_u128() {
    assert_eq!(common::replay("binomial", |c| binomial::<u128>(c.arg(0), c.arg(1))), report(127, 2, 0, 125));
}

#[test]
fn catalan_replays_u64() {
    assert_eq!(common::replay("catalan", |c| catalan::<u64>(c.arg(0))), report(83, 13, 33, 37));
}

#[test]
fn catalan_replays_u128() {
    assert_eq!(common::replay("catalan", |c| catalan::<u128>(c.arg(0))), report(83, 13, 0, 70));
}

#[test]
fn bell_replays_u64() {
    assert_eq!(common::replay("bell", |c| bell::<u64>(c.arg(0))), report(63, 20, 17, 26));
}

#[test]
fn bell_replays_u128() {
    assert_eq!(common::replay("bell", |c| bell::<u128>(c.arg(0))), report(63, 20, 0, 43));
}

#[test]
fn stirling2_replays_u64() {
    assert_eq!(common::replay("stirling2", |c| stirling2::<u64>(c.arg(0), c.arg(1))), report(128, 6, 5, 112));
}

#[test]
fn stirling2_replays_u128() {
    assert_eq!(common::replay("stirling2", |c| stirling2::<u128>(c.arg(0), c.arg(1))), report(128, 6, 0, 117));
}

#[test]
fn stirling1_replays_u64() {
    assert_eq!(common::replay("stirling1", |c| stirling1::<u64>(c.arg(0), c.arg(1))), report(128, 12, 4, 108));
}

#[test]
fn stirling1_replays_u128() {
    assert_eq!(common::replay("stirling1", |c| stirling1::<u128>(c.arg(0), c.arg(1))), report(128, 12, 0, 112));
}
