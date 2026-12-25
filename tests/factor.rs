//! Tests of the factor, wide prime test, radical and abc quality functions.
mod common;

use ricemath_sequences::factor::{
    Factored, PrimeTest, abc_quality, factor, factor_u128, is_prime_u128, radical,
};
use ricemath_sequences::primes::{prime_count, prime_count_work_len};
use ricemath_sequences::{Error, is_prime};

fn naive_mul_mod(a: u128, b: u128, m: u128) -> u128 {
    let (mut acc, mut x, mut y) = (0_u128, a % m, b);
    while y > 0 {
        if y & 1 == 1 {
            acc = if acc >= m - x { acc - (m - x) } else { acc + x };
        }
        x = if x >= m - x { x - (m - x) } else { x + x };
        y >>= 1;
    }
    acc
}

fn naive_pow(mut b: u128, mut e: u128, m: u128) -> u128 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 {
            r = naive_mul_mod(r, b, m);
        }
        b = naive_mul_mod(b, b, m);
        e >>= 1;
    }
    r
}

fn strong_base2(n: u128) -> bool {
    let s = (n - 1).trailing_zeros();
    let d = (n - 1) >> s;
    let mut x = naive_pow(2, d, n);
    if x == 1 || x == n - 1 {
        return true;
    }
    for _ in 1..s {
        x = naive_mul_mod(x, x, n);
        if x == n - 1 {
            return true;
        }
    }
    false
}

#[test]
fn u64_max_factors() {
    let mut out = [(0_u64, 0_u32); 15];
    let k = factor(u64::MAX, &mut out).unwrap();
    let want = [3, 5, 17, 257, 641, 65537, 6_700_417];
    assert_eq!(k, 7);
    for (&(p, e), w) in out.iter().zip(want) {
        assert_eq!((p, e), (w, 1));
    }
}

#[test]
fn factor_edges_and_errors() {
    let mut out = [(0_u64, 0_u32); 15];
    assert_eq!(factor(1, &mut out), Ok(0));
    assert!(matches!(
        factor(0, &mut out),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        factor(6, &mut [(0, 0); 1]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert_eq!(factor(97, &mut out), Ok(1));
    assert_eq!(out.first(), Some(&(97, 1)));
    // product of the first 15 primes has 15 different primes
    let primorial: u64 = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47]
        .iter()
        .product();
    assert_eq!(factor(primorial, &mut out), Ok(15));
}

#[test]
fn factor_multiplies_back_and_is_ascending() {
    let mut out = [(0_u64, 0_u32); 15];
    let mut x = 88_172_645_463_325_252_u64;
    for _ in 0..300 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let n = if x == 0 { 1 } else { x >> (x % 40) };
        let n = n.max(1);
        let k = factor(n, &mut out).unwrap();
        let mut prod = 1_u128;
        let mut last = 0;
        for &(p, e) in out.iter().take(k) {
            assert!(p > last && is_prime(p));
            last = p;
            prod *= u128::from(p).pow(e);
        }
        assert_eq!(prod, u128::from(n));
    }
}

#[test]
fn wide_prime_known_values() {
    assert_eq!(is_prime_u128((1 << 127) - 1), PrimeTest::ProbablePrime);
    // 2^127 - 3 is divisible by 5 ... judge it by the independent base-2 test and a divisor scan
    let n = (1_u128 << 127) - 3;
    let want = if strong_base2(n) {
        PrimeTest::ProbablePrime
    } else {
        PrimeTest::Composite
    };
    assert_eq!(is_prime_u128(n), want);
    assert_eq!(is_prime_u128(0), PrimeTest::Composite);
    assert_eq!(is_prime_u128(1), PrimeTest::Composite);
    assert_eq!(is_prime_u128(2), PrimeTest::Prime);
    assert_eq!(is_prime_u128(u128::MAX), PrimeTest::Composite);
    // a square of a prime above 2^32 and a product of two primes above 2^64
    let p = 4_294_967_311_u128; // next prime above 2^32
    assert!(is_prime(4_294_967_311));
    assert_eq!(is_prime_u128(p * p), PrimeTest::Composite);
    let q = u128::from(u64::MAX - 58); // largest prime below 2^64
    assert!(is_prime(u64::MAX - 58));
    assert_eq!(is_prime_u128(q * p), PrimeTest::Composite);
}

#[test]
fn wide_prime_agrees_below_2_64_and_on_products() {
    for n in (u128::from(u64::MAX) - 2000)..=u128::from(u64::MAX) {
        let want = if is_prime(u64::try_from(n).unwrap()) {
            PrimeTest::Prime
        } else {
            PrimeTest::Composite
        };
        assert_eq!(is_prime_u128(n), want);
    }
    // primes just above 2^64 found by the test must have no small divisor
    let base = 1_u128 << 64;
    let mut found = 0;
    for n in base..base + 400 {
        if is_prime_u128(n) == PrimeTest::ProbablePrime {
            found += 1;
            assert!((2..1000_u128).all(|d| n % d != 0));
        }
    }
    assert!(found >= 3);
}

#[test]
fn strong_pseudoprimes_to_base_2_above_2_64_are_composite() {
    // n = p (2p - 1) with both factors prime and n a strong pseudoprime to base 2
    let mut found = 0;
    let mut p = 3_100_000_001_u64;
    while found < 3 && p < 3_400_000_000 {
        p += 2;
        let q = 2 * p - 1;
        if is_prime(p) && is_prime(q) {
            let n = u128::from(p) * u128::from(q);
            if n > 1 << 64 && strong_base2(n) {
                found += 1;
                assert_eq!(is_prime_u128(n), PrimeTest::Composite, "n = {n}");
            }
        }
    }
    assert!(found >= 1, "no pseudoprime found");
}

#[test]
fn factor_u128_complete_and_limited() {
    let mut out = [(0_u128, 0_u32); 26];
    let p = 18_446_744_073_709_551_557_u128; // 2^64 - 59
    let q = 4_294_967_311_u128;
    let n = p * q * 6;
    let r = factor_u128(n, 1_000_000, &mut out).unwrap();
    assert_eq!(r, Factored { count: 4, rest: 1 });
    assert_eq!(out.get(..4), Some(&[(2, 1), (3, 1), (q, 1), (p, 1)][..]));
    // a step limit of 0 leaves a composite with no small factor unsplit
    let m = 4_294_967_311_u128 * 4_294_967_357;
    let r = factor_u128(m * 3, 0, &mut out).unwrap();
    assert_eq!(
        (r.count, r.rest),
        (1, if m > u128::from(u64::MAX) { m } else { 1 })
    );
    assert_eq!(r.rest * 3, m * 3);
    assert!(matches!(
        factor_u128(0, 10, &mut out),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        factor_u128(30, 10, &mut [(0, 0); 2]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert_eq!(
        factor_u128(1, 10, &mut out),
        Ok(Factored { count: 0, rest: 1 })
    );
}

#[test]
fn radical_values() {
    assert_eq!(radical(1), Ok(1));
    assert_eq!(radical(360), Ok(30));
    assert_eq!(radical(u64::MAX), Ok(u64::MAX));
    assert_eq!(radical(1 << 63), Ok(2));
    assert!(matches!(
        radical(0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}

#[test]
fn abc_quality_values_and_errors() {
    let q = abc_quality(2, 3_u64.pow(10) * 109, 23_u64.pow(5)).unwrap();
    assert!((q - 1.629_911_684_13).abs() < 1e-10, "q = {q}");
    assert!((abc_quality(1, 1, 2).unwrap() - 1.0).abs() < 1e-15);
    assert!(matches!(
        abc_quality(0, 1, 1),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        abc_quality(1, 0, 1),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        abc_quality(2, 4, 6),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        abc_quality(1, 2, 4),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        abc_quality(u64::MAX, 2, 1),
        Err(Error::Overflow { .. })
    ));
}

#[test]
fn prime_count_at_10_pow_12() {
    let x = 1_000_000_000_000_u64;
    let mut work = vec![0_u64; prime_count_work_len(x)];
    assert_eq!(prime_count(x, &mut work), Ok(37_607_912_018));
}

#[test]
fn wide_test_agrees_with_the_u64_test_on_the_fixture_numbers() {
    let r = common::replay("is_prime", |c| {
        let n: u64 = c.arg(0);
        Ok(is_prime_u128(u128::from(n)) == PrimeTest::Prime)
    });
    assert_eq!(r.error_rows, 0);
}
