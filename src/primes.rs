//! Primality, the next and the previous prime, the first primes and the n-th prime, for u64.
//!
//! Status: implemented. Row `PRIMES` writes this module and its test file `tests/primes.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A000040 (the prime numbers).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn is_prime(n: u64) -> bool
//! pub fn next_prime(n: u64) -> Result<u64, Error>
//! pub fn prev_prime(n: u64) -> Result<u64, Error>
//! pub fn primes_into(out: &mut [u64])
//! pub fn nth_prime(n: u32) -> Result<u64, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/primes.yaml` | `is_prime`, `next_prime`, `prev_prime`, `primes_into`, `nth_prime` | `values.tsv` |
//!
//! Input rules and results:
//! `next_prime(n)` is the smallest prime above `n`; `Error::Overflow` when there is none in u64
//! (`n >= 18_446_744_073_709_551_557`, the largest prime below 2^64). `prev_prime(n)` is the
//! largest prime below `n`; `Error::NoValue` for `n <= 2`. `nth_prime(1) = 2`; `n = 0` is
//! `crate::error::invalid("n", ...)`. `primes_into(out)` fills the first `out.len()` primes.
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! is_prime:    crate::arith::is_prime (deterministic for every u64; seed helper)
//! next_prime:  test n + 1, n + 2, ... with is_prime (checked increment: past u64::MAX is
//!              Overflow); prev_prime: test n - 1, n - 2, ... down to 2
//! primes_into: 2, then the odd numbers 3, 5, 7, ... with is_prime
//! nth_prime:   the same walk, counting primes; about n ln n numbers are tested (n = 100_000
//!              tests about 650_000 odd numbers: a few seconds in a debug test build). Prime counting and the n-th prime at large n
//!              are later work (PLAN.md).
//! ```

use crate::error::{Error, invalid, no_value, overflow};

/// Whether `n` is prime (OEIS A000040), deterministically for every `u64`.
///
/// # Errors
///
/// This function has no errors; integers below 2 are not prime.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::primes::is_prime;
/// assert!(is_prime(17));
/// assert!(!is_prime(1));
/// ```
#[must_use]
pub fn is_prime(n: u64) -> bool {
    crate::arith::is_prime(n)
}

/// The smallest prime strictly greater than `n` (OEIS A000040).
///
/// # Errors
///
/// Returns [`Error::Overflow`] when no greater prime fits `u64`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::primes::next_prime;
/// assert_eq!(next_prime(7), Ok(11));
/// ```
pub fn next_prime(mut n: u64) -> Result<u64, Error> {
    loop {
        n = n
            .checked_add(1)
            .ok_or(overflow("no greater prime fits u64"))?;
        if is_prime(n) {
            return Ok(n);
        }
    }
}

/// The largest prime strictly less than `n` (OEIS A000040).
///
/// # Errors
///
/// Returns [`Error::NoValue`] for `n <= 2`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::primes::prev_prime;
/// assert_eq!(prev_prime(7), Ok(5));
/// ```
pub fn prev_prime(mut n: u64) -> Result<u64, Error> {
    if n <= 2 {
        return Err(no_value("no prime below n"));
    }
    loop {
        n -= 1;
        if is_prime(n) {
            return Ok(n);
        }
    }
}

/// Walks 2, then the odd candidates, retaining primes.
fn prime_walk() -> impl Iterator<Item = u64> {
    core::iter::once(2).chain((3..=u64::MAX).step_by(2).filter(|&n| is_prime(n)))
}

/// Fills `out` with the first `out.len()` primes (OEIS A000040).
///
/// # Errors
///
/// This function has no errors; an empty slice is accepted.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::primes::primes_into;
/// let mut out = [0; 4];
/// primes_into(&mut out);
/// assert_eq!(out, [2, 3, 5, 7]);
/// ```
pub fn primes_into(out: &mut [u64]) {
    for (slot, p) in out.iter_mut().zip(prime_walk()) {
        *slot = p;
    }
}

/// The one-based `n`-th prime (OEIS A000040).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `n = 0`.
/// Returns [`Error::Overflow`] if the prime walk exhausts `u64`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::primes::nth_prime;
/// assert_eq!(nth_prime(1), Ok(2));
/// assert_eq!(nth_prime(4), Ok(7));
/// ```
pub fn nth_prime(n: u32) -> Result<u64, Error> {
    if n == 0 {
        return Err(invalid("n", "prime indices start at 1"));
    }
    for (k, p) in (1..=n).zip(prime_walk()) {
        if k == n {
            return Ok(p);
        }
    }
    Err(overflow("the requested prime does not fit u64"))
}

#[cfg(test)]
mod tests {
    use super::prime_walk;

    #[test]
    fn walk_starts_with_two_then_odd_primes() {
        let mut walk = prime_walk();
        for p in [2, 3, 5, 7, 11, 13] {
            assert_eq!(walk.next(), Some(p));
        }
    }
}
