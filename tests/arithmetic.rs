//! Fixture replay and independent identities for multiplicative functions.
mod common;

use common::Report;
use ricemath_sequences::Error;
use ricemath_sequences::arithmetic::{
    big_omega, divisor_count, divisor_sigma, mobius, omega, totient,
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
fn totient_replays() {
    assert_eq!(
        common::replay("totient", |c| totient(c.arg(0))),
        report(114, 1, 0, 113)
    );
}
#[test]
fn mobius_replays() {
    assert_eq!(
        common::replay("mobius", |c| mobius(c.arg(0))),
        report(114, 1, 0, 113)
    );
}
#[test]
fn divisor_count_replays() {
    assert_eq!(
        common::replay("divisor_count", |c| divisor_count(c.arg(0))),
        report(114, 1, 0, 113)
    );
}
#[test]
fn divisor_sigma_replays() {
    assert_eq!(
        common::replay("divisor_sigma", |c| divisor_sigma::<u64>(
            c.arg(0),
            c.arg(1)
        )),
        report(220, 31, 15, 174)
    );
    assert_eq!(
        common::replay("divisor_sigma", |c| divisor_sigma::<u128>(
            c.arg(0),
            c.arg(1)
        )),
        report(220, 31, 0, 189)
    );
}
#[test]
fn omega_replays() {
    assert_eq!(
        common::replay("omega", |c| omega(c.arg(0))),
        report(114, 1, 0, 0)
    );
}
#[test]
fn big_omega_replays() {
    assert_eq!(
        common::replay("big_omega", |c| big_omega(c.arg(0))),
        report(114, 1, 0, 0)
    );
}

#[test]
fn divisor_identities() {
    for n in 1..500 {
        let (mut phi_sum, mut mu_sum) = (0, 0_i64);
        for d in 1..=n {
            if n % d == 0 {
                phi_sum += totient(d).unwrap();
                mu_sum += i64::from(mobius(d).unwrap());
            }
        }
        assert_eq!(phi_sum, n);
        assert_eq!(mu_sum, i64::from(n == 1));
        assert_eq!(divisor_sigma::<u64>(0, n), divisor_count(n));
        assert!(omega(n).unwrap() <= big_omega(n).unwrap());
    }
}

#[test]
fn coprime_multiplicativity() {
    for m in 1..100 {
        for n in 1..100 {
            let (mut a, mut b) = (m, n);
            while b != 0 {
                (a, b) = (b, a % b);
            }
            if a == 1 {
                assert_eq!(
                    totient(m * n).unwrap(),
                    totient(m).unwrap() * totient(n).unwrap()
                );
                assert_eq!(
                    mobius(m * n).unwrap(),
                    mobius(m).unwrap() * mobius(n).unwrap()
                );
                assert_eq!(
                    divisor_count(m * n).unwrap(),
                    divisor_count(m).unwrap() * divisor_count(n).unwrap()
                );
                assert_eq!(
                    divisor_sigma::<u128>(1, m * n).unwrap(),
                    divisor_sigma::<u128>(1, m).unwrap() * divisor_sigma::<u128>(1, n).unwrap()
                );
            }
        }
    }
}

#[test]
fn zero_is_invalid_n() {
    let results = [
        totient(0).map(|_| ()),
        mobius(0).map(|_| ()),
        divisor_count(0).map(|_| ()),
        divisor_sigma::<u64>(0, 0).map(|_| ()),
        divisor_sigma::<u128>(u32::MAX, 0).map(|_| ()),
        omega(0).map(|_| ()),
        big_omega(0).map(|_| ()),
    ];
    for result in results {
        assert!(matches!(result, Err(Error::InvalidInput { name: "n", .. })));
    }
}
