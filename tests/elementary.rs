//! Elementary sequence fixture replay and route P identities.
mod common;

use common::Report;
use ricemath_sequences::Error;
use ricemath_sequences::elementary::{
    double_factorial, factorial, polygonal, polygonal_index, pyramidal, subfactorial,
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

#[test]
fn factorial_replays() {
    assert_eq!(
        common::replay("factorial", |c| factorial::<u64>(c.arg(0))),
        report(43, 8, 14, 21)
    );
    assert_eq!(
        common::replay("factorial", |c| factorial::<u128>(c.arg(0))),
        report(43, 8, 0, 35)
    );
}

#[test]
fn double_factorial_replays() {
    assert_eq!(
        common::replay("double_factorial", |c| double_factorial::<u64>(c.arg(0))),
        report(73, 16, 23, 34)
    );
    assert_eq!(
        common::replay("double_factorial", |c| double_factorial::<u128>(c.arg(0))),
        report(73, 16, 0, 57)
    );
}

#[test]
fn subfactorial_replays() {
    assert_eq!(
        common::replay("subfactorial", |c| subfactorial::<u64>(c.arg(0))),
        report(43, 8, 14, 21)
    );
    assert_eq!(
        common::replay("subfactorial", |c| subfactorial::<u128>(c.arg(0))),
        report(43, 8, 0, 35)
    );
}

#[test]
fn polygonal_replays() {
    assert_eq!(
        common::replay("polygonal", |c| polygonal::<u64>(c.arg(0), c.arg(1))),
        report(110, 38, 29, 0)
    );
    assert_eq!(
        common::replay("polygonal", |c| polygonal::<u128>(c.arg(0), c.arg(1))),
        report(110, 38, 0, 0)
    );
}

#[test]
fn pyramidal_replays() {
    assert_eq!(
        common::replay("pyramidal", |c| pyramidal::<u64>(c.arg(0), c.arg(1))),
        report(110, 41, 29, 0)
    );
    assert_eq!(
        common::replay("pyramidal", |c| pyramidal::<u128>(c.arg(0), c.arg(1))),
        report(110, 41, 0, 0)
    );
}

#[test]
fn polygonal_index_replays() {
    assert_eq!(
        common::replay("polygonal_index", |c| polygonal_index(c.arg(0), c.arg(1))),
        report(141, 12, 0, 0)
    );
}

#[test]
fn factorial_identities() {
    for n in 1..34 {
        assert_eq!(
            factorial::<u128>(n).unwrap(),
            u128::from(n) * factorial::<u128>(n - 1).unwrap()
        );
    }
    for n in 1..16 {
        assert_eq!(
            double_factorial::<u128>(2 * n).unwrap() * double_factorial::<u128>(2 * n - 1).unwrap(),
            factorial::<u128>(2 * n).unwrap()
        );
    }
    for n in 2..34 {
        assert_eq!(
            subfactorial::<u128>(n).unwrap(),
            u128::from(n - 1)
                * (subfactorial::<u128>(n - 1).unwrap() + subfactorial::<u128>(n - 2).unwrap())
        );
    }
}

#[test]
fn figurate_differences_and_membership() {
    for s in [3, 4, 5, 7, 100] {
        for n in 1..200 {
            let p = polygonal::<u64>(s, n).unwrap();
            assert_eq!(
                p - polygonal::<u64>(s, n - 1).unwrap(),
                1 + u64::from(s - 2) * (n - 1)
            );
            assert_eq!(
                pyramidal::<u128>(s, n).unwrap() - pyramidal::<u128>(s, n - 1).unwrap(),
                u128::from(p)
            );
            if n >= 2 {
                assert_eq!(polygonal_index(s, p), Ok(Some(n)));
                assert_eq!(polygonal_index(s, p + 1), Ok(None));
            }
        }
    }
}

#[test]
fn output_types_agree() {
    for n in 0..80 {
        for (small, wide) in [
            (factorial::<u64>(n), factorial::<u128>(n)),
            (double_factorial::<u64>(n), double_factorial::<u128>(n)),
            (subfactorial::<u64>(n), subfactorial::<u128>(n)),
        ] {
            if let Ok(value) = small {
                assert_eq!(wide, Ok(u128::from(value)));
            }
        }
    }
    for s in [3, 4, 5, 7, 100, u32::MAX] {
        for n in (0..200).chain([1 << 32, 1 << 33, u64::MAX]) {
            for (small, wide) in [
                (polygonal::<u64>(s, n), polygonal::<u128>(s, n)),
                (pyramidal::<u64>(s, n), pyramidal::<u128>(s, n)),
            ] {
                if let Ok(value) = small {
                    assert_eq!(wide, Ok(u128::from(value)));
                }
            }
        }
    }
}

#[test]
fn input_checks_precede_arithmetic() {
    for s in 0..3 {
        assert!(matches!(
            polygonal::<u128>(s, u64::MAX),
            Err(Error::InvalidInput { name: "s", .. })
        ));
        assert!(matches!(
            pyramidal::<u128>(s, u64::MAX),
            Err(Error::InvalidInput { name: "s", .. })
        ));
        assert!(matches!(
            polygonal_index(s, 0),
            Err(Error::InvalidInput { name: "s", .. })
        ));
    }
    for s in [3, 4, u32::MAX] {
        assert_eq!(polygonal_index(s, 0), Ok(Some(0)));
        assert_eq!(polygonal_index(s, 1), Ok(Some(1)));
    }
}
