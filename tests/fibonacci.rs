//! Tests of the seed module `fibonacci`: the replay of every fixture row (routes O and X and
//! the type rule) for `u64` and `u128`, and the route P identities.

mod common;

use common::Report;
use ricemath_sequences::fibonacci::{fibonacci, fibonacci_index, fibonacci_into, lucas};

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
fn fibonacci_replays_u64_and_u128() {
    let r = common::replay("fibonacci", |c| fibonacci::<u64>(c.arg(0)));
    assert_eq!(r, report(203, 16, 93, 94));
    let r = common::replay("fibonacci", |c| fibonacci::<u128>(c.arg(0)));
    assert_eq!(r, report(203, 16, 0, 187));
}

#[test]
fn lucas_replays_u64_and_u128() {
    let r = common::replay("lucas", |c| lucas::<u64>(c.arg(0)));
    assert_eq!(r, report(203, 18, 92, 93));
    let r = common::replay("lucas", |c| lucas::<u128>(c.arg(0)));
    assert_eq!(r, report(203, 18, 0, 185));
}

#[test]
fn fibonacci_into_replays_u64_and_u128() {
    let r = common::replay("fibonacci_into", |c| {
        let mut out = vec![0_u64; c.arg(0)];
        fibonacci_into(&mut out).map(|()| out)
    });
    assert_eq!(r, report(10, 1, 3, 6));
    let r = common::replay("fibonacci_into", |c| {
        let mut out = vec![0_u128; c.arg(0)];
        fibonacci_into(&mut out).map(|()| out)
    });
    assert_eq!(r, report(10, 1, 0, 9));
}

#[test]
fn fibonacci_index_replays() {
    let r = common::replay("fibonacci_index", |c| Ok(fibonacci_index(c.arg(0))));
    assert_eq!(r, report(43, 0, 0, 0));
}

/// Route P: `F(m + n) = F(m) F(n + 1) + F(m - 1) F(n)`, Cassini's identity
/// `F(n - 1) F(n + 1) - F(n)^2 = (-1)^n`, `L(n) = F(n - 1) + F(n + 1)`, and
/// `gcd(F(m), F(n)) = F(gcd(m, n))`, in `u128` where the values fit.
#[test]
fn identities_hold() {
    let f = |n: u32| fibonacci::<u128>(n).unwrap();
    for m in 1..60 {
        for n in 0..60 {
            assert_eq!(f(m + n), f(m) * f(n + 1) + f(m - 1) * f(n), "m={m} n={n}");
        }
    }
    for n in 1..90_u32 {
        let lhs =
            i128::try_from(f(n - 1) * f(n + 1)).unwrap() - i128::try_from(f(n) * f(n)).unwrap();
        assert_eq!(lhs, if n % 2 == 0 { 1 } else { -1 }, "n={n}");
        assert_eq!(lucas::<u128>(n).unwrap(), f(n - 1) + f(n + 1), "n={n}");
    }
    let gcd = |mut a: u128, mut b: u128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    for m in 1..100_u32 {
        for n in 1..100_u32 {
            let g = u32::try_from(gcd(u128::from(m), u128::from(n))).unwrap();
            assert_eq!(gcd(f(m), f(n)), f(g), "m={m} n={n}");
        }
    }
}

/// Route P: the `u64` and `u128` results agree wherever `u64` holds the value, and the
/// prefix fill agrees with the single terms; the index inverts the term.
#[test]
fn types_and_forms_agree() {
    let mut out = [0_u128; 187];
    fibonacci_into(&mut out).unwrap();
    for (n, v) in (0_u32..).zip(out) {
        assert_eq!(fibonacci::<u128>(n), Ok(v));
        if let Ok(small) = fibonacci::<u64>(n) {
            assert_eq!(u128::from(small), v);
        }
        let want = if n == 2 { 1 } else { n };
        assert_eq!(fibonacci_index(v), Some(want));
    }
}

#[test]
fn errors_display_their_reason() {
    let e = fibonacci::<u64>(94).unwrap_err();
    assert!(e.to_string().starts_with("overflow"), "{e}");
}
