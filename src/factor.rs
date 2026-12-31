//! Factors of an integer, a prime test to 128 bits, the radical and the abc quality.
//!
//! ```text
//! pub fn is_prime_u128(n: u128) -> PrimeTest
//! pub fn factor(n: u64, out: &mut [(u64, u32)]) -> Result<usize, Error>
//! pub fn factor_u128(n: u128, max_steps: u64, out: &mut [(u128, u32)]) -> Result<Factored, Error>
//! pub fn radical(n: u64) -> Result<u64, Error>
//! pub fn abc_quality(a: u64, b: u64, c: u64) -> Result<f64, Error>
//! ```
//!
//! Method (written from the equations of the task text; see the spec): trial division by small
//! primes, Pollard's rho method in the cycle search of Brent (`x -> x^2 + c mod n`, fixed start
//! value 2, `c = 1, 2, ...`, one gcd per group of products), and for a number above 2^64 the
//! Baillie-PSW test (strong test to base 2, square check, strong Lucas test with the parameters
//! of Selfridge). Products modulo a `u128` are made by exact double-and-add steps, so no value
//! wraps.

use crate::arith::{self, Factors, MAX_FACTORS};
use crate::error::{Error, invalid, overflow};

/// The result of [`is_prime_u128`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrimeTest {
    /// The number is composite (exact).
    Composite,
    /// The number is prime (exact; given for `n < 2^64`).
    Prime,
    /// The number passed the Baillie-PSW test. No composite that passes is known, but there is
    /// no proof, so this is not a certificate of primality.
    ProbablePrime,
}

/// The outcome of [`factor_u128`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Factored {
    /// The number of entries written to `out`.
    pub count: usize,
    /// The part of `n` that is not split (1 when the factorization is complete).
    pub rest: u128,
}

const SMALL: [u64; 25] = [
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
];

fn add_mod(a: u128, b: u128, m: u128) -> u128 {
    // a, b < m
    let (s, carry) = a.overflowing_add(b);
    if carry || s >= m {
        s.wrapping_sub(m)
    } else {
        s
    }
}

fn sub_mod(a: u128, b: u128, m: u128) -> u128 {
    if a >= b { a - b } else { m - (b - a) }
}

/// `a b mod m` for `a, b < m`, exact for every `u128`.
fn mul_mod(a: u128, b: u128, m: u128) -> u128 {
    if let (Ok(x), Ok(y), Ok(k)) = (u64::try_from(a), u64::try_from(b), u64::try_from(m)) {
        return u128::from(arith::mul_mod(x, y, k));
    }
    let mut acc = 0_u128;
    let mut bit = 128_u32;
    while bit > 0 {
        bit -= 1;
        acc = add_mod(acc, acc, m);
        if (b >> bit) & 1 == 1 {
            acc = add_mod(acc, a, m);
        }
    }
    acc
}

fn pow_mod(mut b: u128, mut e: u128, m: u128) -> u128 {
    let mut r = 1 % m;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, m);
        }
        b = mul_mod(b, b, m);
        e >>= 1;
    }
    r
}

fn half_mod(x: u128, n: u128) -> u128 {
    // n odd, x < n
    if x & 1 == 0 {
        x >> 1
    } else {
        (x >> 1) + (n >> 1) + 1
    }
}

/// The Jacobi symbol `(a / n)` for odd `n`.
fn jacobi(a: i128, n: u128) -> i32 {
    let mut t = 1;
    let mut m = n;
    let mut x = a.unsigned_abs() % m;
    if a < 0 && m % 4 == 3 {
        t = -t;
    }
    while x != 0 {
        while x % 2 == 0 {
            x /= 2;
            if matches!(m % 8, 3 | 5) {
                t = -t;
            }
        }
        core::mem::swap(&mut x, &mut m);
        if x % 4 == 3 && m % 4 == 3 {
            t = -t;
        }
        x %= m;
    }
    if m == 1 { t } else { 0 }
}

fn strong_base2(n: u128) -> bool {
    let d0 = n - 1;
    let s = d0.trailing_zeros();
    let d = d0 >> s;
    let mut x = pow_mod(2, d, n);
    if x == 1 || x == n - 1 {
        return true;
    }
    for _ in 1..s {
        x = mul_mod(x, x, n);
        if x == n - 1 {
            return true;
        }
    }
    false
}

/// The strong Lucas test with the parameters of Selfridge; `n` odd, not a square.
fn strong_lucas(n: u128) -> bool {
    let mut d: i128 = 5;
    loop {
        match jacobi(d, n) {
            -1 => break,
            0 if d.unsigned_abs() != n => return false,
            _ => {}
        }
        d = if d > 0 { -(d + 2) } else { -d + 2 };
    }
    let dm = if d >= 0 {
        d.unsigned_abs() % n
    } else {
        sub_mod(0, d.unsigned_abs() % n, n)
    };
    // Q = (1 - D) / 4, exact in i128
    let q = (1 - d) / 4;
    let qm = if q >= 0 {
        q.unsigned_abs() % n
    } else {
        sub_mod(0, q.unsigned_abs() % n, n)
    };
    let k = n + 1; // n < 2^128 - 1 here, as 2^128 - 1 is divisible by 3
    let s = k.trailing_zeros();
    let e = k >> s;
    let (mut u, mut v, mut qk) = (1_u128, 1_u128, qm);
    let mut bit = e.ilog2();
    while bit > 0 {
        bit -= 1;
        u = mul_mod(u, v, n);
        v = sub_mod(mul_mod(v, v, n), add_mod(qk, qk, n), n);
        qk = mul_mod(qk, qk, n);
        if (e >> bit) & 1 == 1 {
            let nu = half_mod(add_mod(u, v, n), n);
            let nv = half_mod(add_mod(mul_mod(dm, u, n), v, n), n);
            u = nu;
            v = nv;
            qk = mul_mod(qk, qm, n);
        }
    }
    if u == 0 || v == 0 {
        return true;
    }
    for _ in 1..s {
        v = sub_mod(mul_mod(v, v, n), add_mod(qk, qk, n), n);
        qk = mul_mod(qk, qk, n);
        if v == 0 {
            return true;
        }
    }
    false
}

/// Tests whether `n` is prime, for every `u128`.
///
/// # Usage
///
/// `n` is any `u128`. Below `2^64` the exact test of the crate answers [`PrimeTest::Prime`] or
/// [`PrimeTest::Composite`]. Above, the answer is [`PrimeTest::Composite`] (exact) or
/// [`PrimeTest::ProbablePrime`]: the Baillie-PSW test (division by small primes, a strong test
/// to base 2, a square check, a strong Lucas test with the parameters of Selfridge). No
/// composite number that passes is known, but there is no proof. For a proof of primality above
/// 64 bits use PARI/GP or FLINT.
///
/// # Examples
/// ```
/// use ricemath_sequences::factor::{PrimeTest, is_prime_u128};
/// assert_eq!(is_prime_u128((1_u128 << 127) - 1), PrimeTest::ProbablePrime);
/// assert_eq!(is_prime_u128(97), PrimeTest::Prime);
/// assert_eq!(is_prime_u128(u128::MAX), PrimeTest::Composite);
/// ```
///
/// # See also
///
/// [`factor_u128`] splits a number; [`crate::is_prime`] is the exact `u64` test.
#[must_use]
pub fn is_prime_u128(n: u128) -> PrimeTest {
    if let Ok(m) = u64::try_from(n) {
        return if arith::is_prime(m) {
            PrimeTest::Prime
        } else {
            PrimeTest::Composite
        };
    }
    for p in SMALL {
        if n % u128::from(p) == 0 {
            return PrimeTest::Composite;
        }
    }
    let r = arith::isqrt(n);
    if r * r == n || !strong_base2(n) || !strong_lucas(n) {
        return PrimeTest::Composite;
    }
    PrimeTest::ProbablePrime
}

/// The prime factors of `n` with their exponents, ascending.
///
/// # Usage
///
/// `n >= 1`; `out` holds the pairs `(prime, exponent)`, at most 15 pairs for a `u64`, so a
/// slice of 15 is always enough. Returns the number of pairs; `n = 1` gives 0.
///
/// # Errors
/// [`Error::InvalidInput`] (`n`) for `n = 0`; [`Error::InvalidInput`] (`out`) when `out` is
/// shorter than the number of different primes.
///
/// # Examples
/// ```
/// use ricemath_sequences::factor::factor;
/// let mut out = [(0_u64, 0_u32); 15];
/// assert_eq!(factor(360, &mut out), Ok(3));
/// assert_eq!(out.get(..3), Some(&[(2, 3), (3, 2), (5, 1)][..]));
/// ```
///
/// # See also
///
/// [`radical`], [`factor_u128`].
pub fn factor(n: u64, out: &mut [(u64, u32)]) -> Result<usize, Error> {
    if n == 0 {
        return Err(invalid("n", "n must be at least 1"));
    }
    let mut f: Factors = [(0, 0); MAX_FACTORS];
    let len = arith::factor(n, &mut f);
    if out.len() < len {
        return Err(invalid("out", "out is shorter than the number of primes"));
    }
    for (o, s) in out.iter_mut().zip(f.iter().take(len)) {
        *o = *s;
    }
    Ok(len)
}

fn insert(out: &mut [(u128, u32)], len: &mut usize, p: u128) -> Result<(), Error> {
    let mut i = 0;
    while i < *len {
        match out.get(i) {
            Some(&(q, _)) if q == p => {
                if let Some(e) = out.get_mut(i) {
                    e.1 += 1;
                }
                return Ok(());
            }
            Some(&(q, _)) if q > p => break,
            _ => {}
        }
        i += 1;
    }
    if *len >= out.len() {
        return Err(invalid("out", "out is shorter than the number of primes"));
    }
    out.copy_within(i..*len, i + 1);
    if let Some(e) = out.get_mut(i) {
        *e = (p, 1);
    }
    *len += 1;
    Ok(())
}

/// A divisor of the odd composite `n` by Brent's cycle search, or `None` when `steps` ran out.
fn rho(n: u128, steps: &mut u64) -> Option<u128> {
    let mut c = 1_u128;
    loop {
        let f = |x: u128| add_mod(mul_mod(x, x, n), c % n, n);
        let (mut y, mut r, mut q, mut g) = (2_u128, 1_u64, 1_u128, 1_u128);
        let mut x = y;
        let mut ys = y;
        while g == 1 {
            x = y;
            for _ in 0..r {
                y = f(y);
            }
            let mut k = 0;
            while k < r && g == 1 {
                ys = y;
                let m = 64.min(r - k);
                for _ in 0..m {
                    if *steps == 0 {
                        return None;
                    }
                    *steps -= 1;
                    y = f(y);
                    q = mul_mod(q, x.abs_diff(y), n);
                }
                g = arith::gcd(q, n);
                k += 64;
            }
            r *= 2;
        }
        if g == n {
            loop {
                if *steps == 0 {
                    return None;
                }
                *steps -= 1;
                ys = f(ys);
                g = arith::gcd(x.abs_diff(ys), n);
                if g > 1 {
                    break;
                }
            }
        }
        if g != n {
            return Some(g);
        }
        c += 1;
    }
}

/// The prime factors of a `u128` found within a step limit.
///
/// # Usage
///
/// `n >= 1`. `max_steps` limits the steps of the rho method (one step is one evaluation of
/// `x -> x^2 + c`); trial division and the prime tests are not counted. `out` holds the pairs
/// `(prime, exponent)`, ascending; 26 pairs are always enough. Factors above 2^64 are
/// probable primes in the sense of [`is_prime_u128`]. The outcome holds the number of pairs and
/// the part of `n` that is not split (1 when complete); `rest` is a product of unsplit
/// composites. The start values are fixed, so each run gives the same steps. It never loops
/// without a limit.
///
/// # Errors
/// [`Error::InvalidInput`] for `n = 0`, or when `out` is too short.
///
/// # Examples
/// ```
/// use ricemath_sequences::factor::factor_u128;
/// let mut out = [(0_u128, 0_u32); 26];
/// let r = factor_u128(1_u128 << 100, 1000, &mut out).unwrap();
/// assert_eq!((r.count, r.rest, out[0]), (1, 1, (2, 100)));
/// ```
///
/// # See also
///
/// [`factor`] for a `u64`.
pub fn factor_u128(n: u128, max_steps: u64, out: &mut [(u128, u32)]) -> Result<Factored, Error> {
    if n == 0 {
        return Err(invalid("n", "n must be at least 1"));
    }
    let mut len = 0;
    let mut rest = 1_u128;
    let mut steps = max_steps;
    let mut stack = [0_u128; 130];
    let mut top = 1;
    if let Some(s) = stack.first_mut() {
        *s = n;
    }
    while top > 0 {
        top -= 1;
        let mut m = stack.get(top).copied().unwrap_or(1);
        for p in SMALL {
            let p = u128::from(p);
            while m % p == 0 {
                m /= p;
                insert(out, &mut len, p)?;
            }
        }
        if m == 1 {
            continue;
        }
        if let Ok(small) = u64::try_from(m) {
            let mut f: Factors = [(0, 0); MAX_FACTORS];
            let k = arith::factor(small, &mut f);
            for &(p, e) in f.iter().take(k) {
                for _ in 0..e {
                    insert(out, &mut len, u128::from(p))?;
                }
            }
            continue;
        }
        if is_prime_u128(m) == PrimeTest::ProbablePrime {
            insert(out, &mut len, m)?;
            continue;
        }
        let r = arith::isqrt(m);
        let d = if r * r == m {
            Some(r)
        } else {
            rho(m, &mut steps)
        };
        match d {
            Some(d) => {
                for part in [d, m / d] {
                    if let Some(s) = stack.get_mut(top) {
                        *s = part;
                        top += 1;
                    }
                }
            }
            None => rest *= m,
        }
    }
    Ok(Factored { count: len, rest })
}

/// The radical of `n`: the product of its different primes.
///
/// # Usage
///
/// `n >= 1`; `radical(1) = 1`. The result is at most `n`, so it never overflows.
///
/// # Errors
/// [`Error::InvalidInput`] (`n`) for `n = 0`.
///
/// # Examples
/// ```
/// use ricemath_sequences::factor::radical;
/// assert_eq!(radical(360), Ok(30));
/// ```
///
/// # See also
///
/// [`abc_quality`] uses the radical.
pub fn radical(n: u64) -> Result<u64, Error> {
    let mut f = [(0_u64, 0_u32); MAX_FACTORS];
    let len = factor(n, &mut f)?;
    Ok(f.iter().take(len).map(|&(p, _)| p).product())
}

/// The natural logarithm of a `u64 >= 1` (series of the atanh form; about 1 ulp).
fn ln_u64(x: u64) -> f64 {
    // x as f64 rounds above 2^53; split into two exact parts.
    let hi = u32::try_from(x >> 32).unwrap_or(0);
    let lo = u32::try_from(x & 0xFFFF_FFFF).unwrap_or(0);
    let xf = f64::from(hi) * 4_294_967_296.0 + f64::from(lo);
    let bits = xf.to_bits();
    let mut e = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(1023) - 1023;
    let mut m = f64::from_bits((bits & 0x000F_FFFF_FFFF_FFFF) | (1023_u64 << 52));
    if m > core::f64::consts::SQRT_2 {
        m /= 2.0;
        e += 1;
    }
    let s = (m - 1.0) / (m + 1.0);
    let s2 = s * s;
    let (mut term, mut sum) = (s, 0.0);
    let mut k = 1.0;
    for _ in 0..16 {
        sum += term / k;
        term *= s2;
        k += 2.0;
    }
    f64::from(e) * core::f64::consts::LN_2 + 2.0 * sum
}

/// The quality of an abc triple: `ln c / (ln rad(a) + ln rad(b) + ln rad(c))`.
///
/// # Usage
///
/// `a, b >= 1`, `a + b = c` and `gcd(a, b) = 1`. The result is a dimensionless `f64`; a value
/// above 1 is a good triple. The logarithms are computed with exact integer radicals and a
/// series, so the result is within a few ulp.
///
/// # Errors
/// [`Error::InvalidInput`] for `a = 0`, `b = 0`, `gcd(a, b) > 1` or `a + b != c`;
/// [`Error::Overflow`] when `a + b` does not fit a `u64`.
///
/// # Examples
/// ```
/// use ricemath_sequences::factor::abc_quality;
/// let q = abc_quality(2, 59_049 * 109, 23_u64.pow(5)).unwrap();
/// assert!((q - 1.629_911_684_13).abs() < 1e-10);
/// ```
///
/// # See also
///
/// [`radical`]. No `_u`, `_propagate` or `_f32` version exists: the inputs are exact integers
/// and have no uncertainty.
pub fn abc_quality(a: u64, b: u64, c: u64) -> Result<f64, Error> {
    if a == 0 {
        return Err(invalid("a", "a must be at least 1"));
    }
    if b == 0 {
        return Err(invalid("b", "b must be at least 1"));
    }
    let sum = a
        .checked_add(b)
        .ok_or_else(|| overflow("a + b does not fit a u64"))?;
    if sum != c {
        return Err(invalid("c", "c must equal a + b"));
    }
    if arith::gcd(u128::from(a), u128::from(b)) != 1 {
        return Err(invalid("b", "a and b must be coprime"));
    }
    let den = ln_u64(radical(a)?) + ln_u64(radical(b)?) + ln_u64(radical(c)?);
    Ok(ln_u64(c) / den)
}

#[rustfmt::skip]
#[path = "generated/factor.rs"]
mod forms;
pub use forms::*;
