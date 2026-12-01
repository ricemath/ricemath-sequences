//! The multiplicative functions of number theory for u64: Euler's totient, the Moebius function, the number and the sums of divisors, and the numbers of prime factors.
//!
//! Status: implemented. Row `MULTIPLICATIVE-FUNCTIONS` writes this module and its test file `tests/arithmetic.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A000010 (totient), A008683 (Moebius), A000005 (number of divisors), A000203 (sum of divisors, k = 1), A001221 (omega), A001222 (big omega).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn totient(n: u64) -> Result<u64, Error>
//! pub fn mobius(n: u64) -> Result<i8, Error>
//! pub fn divisor_count(n: u64) -> Result<u64, Error>
//! pub fn divisor_sigma<T: Uint>(k: u32, n: u64) -> Result<T, Error>
//! pub fn omega(n: u64) -> Result<u32, Error>
//! pub fn big_omega(n: u64) -> Result<u32, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/arithmetic.yaml` | `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega` | `values.tsv` |
//!
//! Input rules and results:
//! Every function refuses `n = 0`: `crate::error::invalid("n", ...)`. For `n = 1` the empty
//! factorization gives `totient` 1, `mobius` 1, `divisor_count` 1, `divisor_sigma` 1, `omega` 0
//! and `big_omega` 0.
//! `divisor_sigma` gives `sum over d | n of d^k` (k = 0 is the divisor count); above `T` it is
//! `Error::Overflow`.
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! Factor n once with the seed helper `crate::arith::factor(n, &mut f)`
//! (`f: crate::arith::Factors`, ascending primes with exponents; it returns the count). Then:
//! totient = product of p^(e-1) (p - 1); mobius = 0 if some e > 1, else (-1)^(count);
//! divisor_count = product of (e + 1) (far below u64::MAX);
//! divisor_sigma = product over p of (1 + p^k + p^2k + ... + p^ek), each term and each partial
//! sum and product checked in u128 (every intermediate is at most the result), then `fit`;
//! omega = count; big_omega = sum of e.
//! ```

use crate::arith::{Factors, factor};
use crate::error::{Error, invalid, overflow};
use crate::uint::{Uint, fit};

const REASON: &str = "the divisor sum does not fit the output type";

/// Validates the domain and factors once into a fixed buffer.
fn factors(n: u64) -> Result<Factors, Error> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    let mut out: Factors = [(0, 0); crate::arith::MAX_FACTORS];
    factor(n, &mut out);
    Ok(out)
}

/// Euler's totient, the count of integers in `1..=n` coprime to `n` (OEIS A000010).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `n` for zero.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::arithmetic::totient;
/// assert_eq!(totient(12), Ok(4));
/// ```
pub fn totient(n: u64) -> Result<u64, Error> {
    let mut result = 1_u64;
    for (p, e) in factors(n)?.into_iter().filter(|&(_, e)| e != 0) {
        // Each factor and partial product is at most n.
        result *= p.pow(e - 1) * (p - 1);
    }
    Ok(result)
}

/// The Moebius function: zero for a square factor, otherwise the parity sign (OEIS A008683).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `n` for zero.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::arithmetic::mobius;
/// assert_eq!(mobius(6), Ok(1));
/// ```
pub fn mobius(n: u64) -> Result<i8, Error> {
    let mut result = 1;
    for (_, e) in factors(n)?.into_iter().filter(|&(_, e)| e != 0) {
        if e > 1 {
            return Ok(0);
        }
        result = -result;
    }
    Ok(result)
}

/// The number of positive divisors of `n` (OEIS A000005).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `n` for zero.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::arithmetic::divisor_count;
/// assert_eq!(divisor_count(12), Ok(6));
/// ```
pub fn divisor_count(n: u64) -> Result<u64, Error> {
    let mut result = 1;
    for (_, e) in factors(n)?.into_iter().filter(|&(_, e)| e != 0) {
        result *= u64::from(e) + 1;
    }
    Ok(result)
}

/// The sum of the k-th powers of positive divisors (OEIS A000203 for `k = 1`).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `n` for zero.
/// Returns [`Error::Overflow`] when the exact sum exceeds `T`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::arithmetic::divisor_sigma;
/// assert_eq!(divisor_sigma::<u64>(1, 12), Ok(28));
/// ```
pub fn divisor_sigma<T: Uint>(k: u32, n: u64) -> Result<T, Error> {
    let mut result = 1_u128;
    for (p, e) in factors(n)?.into_iter().filter(|&(_, e)| e != 0) {
        let power = u128::from(p).checked_pow(k).ok_or(overflow(REASON))?;
        let (mut term, mut sum) = (1_u128, 1_u128);
        for _ in 0..e {
            term = term.checked_mul(power).ok_or(overflow(REASON))?;
            sum = sum.checked_add(term).ok_or(overflow(REASON))?;
        }
        result = result.checked_mul(sum).ok_or(overflow(REASON))?;
    }
    fit(result, REASON)
}

/// The number of distinct prime factors of `n` (OEIS A001221).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `n` for zero.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::arithmetic::omega;
/// assert_eq!(omega(12), Ok(2));
/// ```
pub fn omega(n: u64) -> Result<u32, Error> {
    Ok(factors(n)?
        .into_iter()
        .map(|(_, e)| u32::from(e != 0))
        .sum())
}

/// The number of prime factors of `n`, counted with multiplicity (OEIS A001222).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `n` for zero.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::arithmetic::big_omega;
/// assert_eq!(big_omega(12), Ok(3));
/// ```
pub fn big_omega(n: u64) -> Result<u32, Error> {
    Ok(factors(n)?.into_iter().map(|(_, e)| e).sum())
}

#[cfg(test)]
mod tests {
    use super::factors;

    #[test]
    fn factor_buffer_has_empty_identity_and_sorted_factors() {
        assert!(factors(0).is_err());
        assert!(factors(1).unwrap().iter().all(|&entry| entry == (0, 0)));
        let f = factors(12).unwrap();
        let mut nonzero = f.into_iter().filter(|&(_, e)| e != 0);
        assert_eq!(nonzero.next(), Some((2, 2)));
        assert_eq!(nonzero.next(), Some((3, 1)));
        assert_eq!(nonzero.next(), None);
    }
}
