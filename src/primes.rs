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
//! Method (exact results and overflow rules are unchanged):
//!
//! ```text
//! is_prime:    crate::arith::is_prime (deterministic for every u64; seed helper)
//! next_prime:  test n + 1, n + 2, ... with is_prime (checked increment: past u64::MAX is
//!              Overflow); prev_prime: test n - 1, n - 2, ... down to 2
//! primes_into: segmented sieve of Eratosthenes, 16,384 odd candidates per segment.
//! nth_prime:   the same sieve, counting primes. Fixed base flags cover divisors through
//!              8193; larger divisors use is_prime, so the sieve adds no input limit.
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
/// It tests small primes first, then runs a [Miller-Rabin](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test) strong-probable-prime test with fixed bases, which is exact for every `u64`. [`next_prime`] and [`prev_prime`] use this test to search. [`primes_into`] and [`nth_prime`] use a segmented sieve, with this test for divisors beyond the base flags.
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

// Each segment represents 16,384 odd candidates (32,768 integers).
const SEGMENT_LEN: usize = 16_384;
const BASE_LEN: usize = 4096;

/// Odd primes in a fixed segment; base flags cover odd divisors through 8193.
struct PrimeSieve {
    base: [bool; BASE_LEN],
    segment: [bool; SEGMENT_LEN],
    low: u64,
    next_low: Option<u64>,
    cursor: usize,
}

impl PrimeSieve {
    fn new() -> Self {
        let mut base = [true; BASE_LEN];
        for index in 0..BASE_LEN {
            let p = 2 * index + 3;
            if p * p > 2 * BASE_LEN + 1 {
                break;
            }
            if base.get(index) == Some(&true) {
                for flag in base.iter_mut().skip((p * p - 3) / 2).step_by(p) {
                    *flag = false;
                }
            }
        }
        Self {
            base,
            segment: [false; SEGMENT_LEN],
            low: 3,
            next_low: Some(3),
            cursor: SEGMENT_LEN,
        }
    }

    fn refill(&mut self) -> Option<()> {
        self.low = self.next_low.take()?;
        // Clamp only the final segment's endpoint, never a returned prime.
        let high = self.low.saturating_add(32_766);
        self.next_low = high.checked_add(2);
        let length = usize::try_from((high - self.low) / 2 + 1).ok()?;
        self.segment.fill(false);
        for flag in self.segment.iter_mut().take(length) {
            *flag = true;
        }
        let mut p = 3_u64;
        while p <= high / p {
            let base_index = usize::try_from((p - 3) / 2).ok()?;
            let prime = self
                .base
                .get(base_index)
                .copied()
                .unwrap_or_else(|| is_prime(p));
            if prime {
                self.strike(p, high);
            }
            p += 2;
        }
        self.cursor = 0;
        Some(())
    }

    fn strike(&mut self, p: u64, high: u64) {
        // p <= high / p, so its square fits. Starting at p² keeps p itself.
        let square = p * p;
        let remainder = self.low % p;
        let distance = if remainder == 0 { 0 } else { p - remainder };
        let Some(mut first) = self.low.checked_add(distance) else {
            return;
        };
        first = first.max(square);
        if first % 2 == 0 {
            let Some(odd) = first.checked_add(p) else {
                return;
            };
            first = odd;
        }
        if first > high {
            return;
        }
        if let (Ok(start), Ok(stride)) =
            (usize::try_from((first - self.low) / 2), usize::try_from(p))
        {
            for flag in self.segment.iter_mut().skip(start).step_by(stride) {
                *flag = false;
            }
        }
    }
}

impl Iterator for PrimeSieve {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        loop {
            if self.cursor == SEGMENT_LEN {
                self.refill()?;
            }
            let index = self.cursor;
            self.cursor += 1;
            if self.segment.get(index) == Some(&true) {
                return self.low.checked_add(2 * u64::try_from(index).ok()?);
            }
        }
    }
}

/// Lists 2, then primes from successive odd segments without allocation.
fn prime_walk() -> impl Iterator<Item = u64> {
    core::iter::once(2).chain(PrimeSieve::new())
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
/// It counts primes with a segmented sieve and fixed stack storage.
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

/// The number of `u64` entries that [`prime_count`] needs for `x`: `2 (floor(sqrt(x)) + 1)`.
///
/// # Usage
///
/// Allocate a slice of this length for [`prime_count`]. It counts entries, not bytes; for
/// `x = 10^10` it is 200 002. It saturates at `usize::MAX`.
///
/// # Examples
/// ```
/// use ricemath_sequences::primes::prime_count_work_len;
/// assert_eq!(prime_count_work_len(100), 22);
/// ```
///
/// # See also
///
/// [`prime_count`] uses this work length.
#[must_use]
pub fn prime_count_work_len(x: u64) -> usize {
    let r = x.isqrt();
    usize::try_from(r).map_or(usize::MAX, |r| r.saturating_add(1).saturating_mul(2))
}

/// The number of primes `<= x`, the prime counting function pi(x).
///
/// # Usage
///
/// `x` is an integer in `0..=u64::MAX`; the cost grows as `x^(3/4)` and the work memory as
/// `sqrt(x)`, so `x` up to `10^10` is fast. `work` has at least [`prime_count_work_len`]`(x)`
/// entries (overwritten). The count is exact; there is no unit and no tolerance.
///
/// # Errors
/// Returns [`Error::InvalidInput`] (`work`) if `work` is shorter than [`prime_count_work_len`]`(x)`
/// (for `x < 2` no work is needed).
///
/// # Examples
/// ```
/// use ricemath_sequences::primes::{prime_count, prime_count_work_len};
/// let mut work = [0u64; 22];
/// assert_eq!(prime_count(100, &mut work).unwrap(), 25);
/// ```
///
/// # How it fits
///
/// It sieves the counts `S(v)` for all `v = floor(x/i)`: start with `S(v) = v - 1` and, for each
/// prime `p` with `p^2 <= x`, subtract `S(floor(v/p)) - S(p-1)` from the largest `v` down to `p^2`.
///
/// # See also
///
/// [`nth_prime`] is the inverse: `prime_count(nth_prime(n)) = n`. [`is_prime`] tests one number.
pub fn prime_count(x: u64, work: &mut [u64]) -> Result<u64, Error> {
    if x < 2 {
        return Ok(0);
    }
    let r = x.isqrt();
    let width = usize::try_from(r).map_err(|_| invalid("x", "x is too large for work"))? + 1;
    if work.len() < 2 * width {
        return Err(invalid(
            "work",
            "work needs prime_count_work_len(x) entries",
        ));
    }
    let (lo, hi) = work.split_at_mut(width);
    // lo[v] = S(v) for v <= r; hi[i] = S(floor(x / i)) for i <= r.
    for (v, s) in (0u64..).zip(lo.iter_mut()) {
        *s = v.saturating_sub(1);
    }
    for (i, s) in (0u64..).zip(hi.iter_mut()) {
        *s = x.checked_div(i).map_or(0, |q| q.saturating_sub(1));
    }
    let at = |i: u64| usize::try_from(i).unwrap_or(usize::MAX);
    for p in 2..=r {
        let sp = lo.get(at(p - 1)).copied().unwrap_or(0);
        if lo.get(at(p)).copied().unwrap_or(0) == sp {
            continue;
        }
        let p2 = p * p;
        for i in 1..=r.min(x / p2) {
            let ip = i * p;
            let below = if ip <= r {
                hi.get(at(ip)).copied()
            } else {
                lo.get(at(x / ip)).copied()
            }
            .unwrap_or(0);
            if let Some(s) = hi.get_mut(at(i)) {
                *s -= below - sp;
            }
        }
        for v in (p2..=r).rev() {
            let below = lo.get(at(v / p)).copied().unwrap_or(0);
            if let Some(s) = lo.get_mut(at(v)) {
                *s -= below - sp;
            }
        }
    }
    hi.get(1)
        .copied()
        .ok_or_else(|| invalid("work", "work is too short"))
}

#[cfg(test)]
mod tests {
    use super::{PrimeSieve, prime_walk};

    #[test]
    fn walk_starts_with_two_then_odd_primes() {
        let mut walk = prime_walk();
        for p in [2, 3, 5, 7, 11, 13] {
            assert_eq!(walk.next(), Some(p));
        }
    }

    #[test]
    fn divisors_beyond_base_flags_remove_their_squares() {
        let p = super::next_prime(8193).unwrap();
        let mut sieve = PrimeSieve::new();
        sieve.next_low = Some(p * p - 100);
        assert_eq!(sieve.refill(), Some(()));
        for (index, &flag) in sieve.segment.iter().enumerate() {
            let candidate = sieve.low + 2 * u64::try_from(index).unwrap();
            assert_eq!(flag, super::is_prime(candidate), "candidate {candidate}");
        }
    }

    #[test]
    fn striking_near_u64_max_does_not_wrap() {
        let mut sieve = PrimeSieve::new();
        sieve.low = u64::MAX - 32_766;
        for p in [3, 5, 7, u64::from(u32::MAX) - 4] {
            sieve.segment.fill(true);
            sieve.strike(p, u64::MAX);
            for (index, &flag) in sieve.segment.iter().enumerate() {
                let candidate = sieve.low + 2 * u64::try_from(index).unwrap();
                assert_eq!(
                    flag,
                    candidate % p != 0,
                    "candidate {candidate}, divisor {p}"
                );
            }
        }
        // Exhaust the final segment without attempting to advance past u64::MAX.
        sieve.segment.fill(false);
        sieve.cursor = 0;
        sieve.next_low = None;
        assert_eq!(sieve.next(), None);
        assert_eq!(sieve.next(), None);
    }
}
