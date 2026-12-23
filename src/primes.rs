//! Primality, the next and the previous prime, the first primes and the n-th prime, for u64.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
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
/// # Usage
///
/// Use it to test one number; use [`primes_into`] to list the first primes.
/// `n` is any `u64`; integers below 2 are not prime.
/// The answer is exact for every `u64`, not "probably prime".
/// Common mistakes: treating 1 as a prime.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::is_prime;
/// assert!(is_prime(17));
/// assert!(!is_prime(1));
/// assert!(!is_prime(3_215_031_751)); // a strong pseudoprime to small bases
/// ```
///
/// # How it fits
///
/// It tests small primes first, then runs a [Miller-Rabin](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test) strong-probable-prime test with fixed bases, which is exact for every `u64`. [`next_prime`], [`prev_prime`], [`primes_into`] and [`nth_prime`] are built on this test.
///
/// # See also
///
/// - [`next_prime`]: the first prime above a number.
/// - [`prev_prime`]: the last prime below a number.
/// - [`primes_into`]: the batch listing from 2.
#[must_use]
pub fn is_prime(n: u64) -> bool {
    crate::arith::is_prime(n)
}

/// The smallest prime strictly greater than `n` (OEIS A000040).
///
/// # Usage
///
/// Use it to search upward; use [`prev_prime`] to search downward.
/// `n` is any `u64`; the result is above `n`, also when `n` is prime.
/// The largest prime in `u64` is `18_446_744_073_709_551_557`.
/// Common mistakes: expecting `n` back when `n` is prime.
///
/// # Errors
///
/// Returns [`Error::Overflow`] when no greater prime fits `u64`
/// (`n >= 18_446_744_073_709_551_557`).
///
/// # Examples
///
/// ```
/// use ricemath_sequences::next_prime;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     assert_eq!(next_prime(7)?, 11);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It tests the numbers above `n` one by one for being a [prime](https://en.wikipedia.org/wiki/Prime_number). [`prev_prime`] is the mirror; [`nth_prime`] finds a prime by its place; [`is_prime`] tests `n` itself.
///
/// # See also
///
/// - [`prev_prime`]: the largest prime below `n`.
/// - [`is_prime`]: tests `n` itself.
/// - [`nth_prime`]: finds a prime by its position, not by size.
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
/// # Usage
///
/// Use it to search downward; use [`next_prime`] to search upward.
/// `n` is a `u64` of at least 3; the result is below `n`, also when `n` is prime.
/// Common mistakes: expecting `n` back when `n` is prime; calling it with `n = 2`.
///
/// # Errors
///
/// Returns [`Error::NoValue`] for `n <= 2`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::prev_prime;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     assert_eq!(prev_prime(7)?, 5);
///     assert!(prev_prime(2).is_err());
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It tests the numbers below `n` one by one for being a [prime](https://en.wikipedia.org/wiki/Prime_number). [`next_prime`] is the mirror; [`is_prime`] tests `n` itself.
///
/// # See also
///
/// - [`next_prime`]: the smallest prime above `n`.
/// - [`is_prime`]: tests `n` itself.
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
/// # Usage
///
/// Use it for a list of primes from 2; use [`nth_prime`] for a single one by position.
/// `out.len()` is the number of primes, not an upper limit on their value.
/// An empty slice is accepted.
/// Common mistakes: expecting all primes below `out.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::primes_into;
/// let mut out = [0; 4];
/// primes_into(&mut out);
/// assert_eq!(out, [2, 3, 5, 7]);
/// ```
///
/// # How it fits
///
/// It lists the [prime numbers](https://en.wikipedia.org/wiki/Prime_number) in order into your slice. [`nth_prime`] gives one prime by its place, and [`next_prime`] gives the next prime after a number.
///
/// # See also
///
/// - [`nth_prime`]: one prime by its position.
/// - [`next_prime`]: continues from any start value.
/// - [`is_prime`]: tests one number.
///
/// # Buffer state after an error
///
/// Not applicable: this function returns no error, and it writes every entry of `out`.
pub fn primes_into(out: &mut [u64]) {
    for (slot, p) in out.iter_mut().zip(prime_walk()) {
        *slot = p;
    }
}

/// The one-based `n`-th prime (OEIS A000040).
///
/// # Usage
///
/// Use it for one prime by position; use [`primes_into`] for all of the first primes.
/// `n >= 1` is the position: `nth_prime(1) = 2`.
/// It walks the candidates one by one: `n = 100_000` takes a few seconds in a debug build.
/// Common mistakes: starting at `n = 0`; calling it in a loop to list primes.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `n = 0` (name `n`).
/// Returns [`Error::Overflow`] if the prime walk exhausts `u64`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::nth_prime;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     assert_eq!(nth_prime(1)?, 2);
///     assert_eq!(nth_prime(4)?, 7);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It counts the [prime numbers](https://en.wikipedia.org/wiki/Prime_number) in order until it reaches the `n`-th. [`primes_into`] gives a table of primes, and [`next_prime`] finds a prime by size.
///
/// # See also
///
/// - [`primes_into`]: the batch form, the first primes in one walk.
/// - [`next_prime`]: the next prime after a value.
/// - [`is_prime`]: tests one number.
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
