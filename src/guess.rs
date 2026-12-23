//! A guess of an integer linear recurrence from the first terms of a sequence.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented. Row `GUESS-LINEAR-RECURRENCE` writes this module and its test file `tests/guess.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! OEIS references (A-numbers only; no OEIS data is used): none.
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn guess_linear_recurrence(seq: &[i128], out: &mut [i128], work: &mut [u64]) -> Result<Option<usize>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/guess.yaml` | `guess_linear_recurrence` | `values.tsv` |
//!
//! Input rules and results:
//! Checks in this order: `out.len() < seq.len()` (name `out`), `work.len() < 5 * seq.len() + 2`
//! (name `work`). `Ok(Some(L))` with `out[..L] = c_1, ..., c_L` (integers) when the method
//! finds the shortest recurrence `a_i = sum c_j a_(i-j)`, `2 L <= seq.len()`, and the check
//! over i128 holds for every term; `Ok(None)` otherwise (no integer recurrence of that
//! length, a rational one such as `a_i = a_(i-1) / 2`, or too few terms). All zeros and the
//! empty sequence give `Some(0)`. Overflow rule: in the final check each product and partial
//! sum is a checked i128 step; the first that does not fit is `Error::Overflow` (the fixture
//! holds such a row: `2^126 + i`).
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! 1. P1 = 2^61 - 1, P2 = 2^31 - 1 (both prime). Reduce seq mod P1 (rem_euclid) into work,
//!    run crate::berlekamp_massey::berlekamp_massey (the row SEQ-BERLEKAMP-MASSEY) with the
//!    rest of work; L1 and coefficients r1. If 2 L1 > seq.len(): None.
//! 2. The same mod P2: L2, r2 (keep r1 in work). L2 != L1: None.
//! 3. CRT lift of each coefficient: x = r1 + P1 * (((r2 - r1) mod P2) * inv(P1 mod P2) mod P2),
//!    0 <= x < P1 P2 (< 2^92); c = x - P1 P2 when x > P1 P2 / 2 (the symmetric residue).
//! 4. Check: for i = L..len, sum over j = 1..=L (ascending) of c_j * seq[i - j], checked i128;
//!    a mismatch gives None. Write c into out and return Some(L).
//! The fixture route O is the exact Berlekamp-Massey over the rationals; the generator also
//! runs this method in Python and stops where the two differ (except the overflow rule).
//! ```

use crate::Error;
use crate::arith::{mul_mod, pow_mod};
use crate::berlekamp_massey::berlekamp_massey;
use crate::error::{check_len, invalid, overflow};

const P1: u64 = (1 << 61) - 1;
const P2: u64 = (1 << 31) - 1;
const REASON: &str = "recurrence check product or partial sum does not fit i128";

/// Guesses integer coefficients `c_j` with `a_i = sum c_j a_(i-j)`.
///
/// # Usage
///
/// Use this to infer a recurrence from a prefix of exact integer terms. Supply
/// `out` with at least `seq.len()` entries and `work` with at least
/// `5 * seq.len() + 2` entries. Only `out[..L]` holds the inferred coefficients.
/// A recurrence that matches the prefix need not predict subsequent terms.
///
/// Uses Berlekamp-Massey over two primes, a symmetric CRT lift, and an exact
/// check in i128. Returns `Some(L)` and writes the first `L` entries of `out`
/// when the check holds and `2 * L <= seq.len()`, or `None` otherwise.
/// Empty and zero sequences give `Some(0)`. There is no OEIS reference.
///
/// # Errors
/// Returns [`Error::InvalidInput`] when `out.len() < seq.len()` or
/// `work.len() < 5 * seq.len() + 2`, checked in that order.
/// Returns [`Error::Overflow`] at the first product or partial sum of the
/// exact check that does not fit i128, even if cancellation would follow.
///
/// # Examples
/// ```
/// let mut out = [0; 6];
/// let mut work = [0; 32];
/// let length = ricemath_sequences::guess::guess_linear_recurrence(
///     &[0, 1, 1, 2, 3, 5], &mut out, &mut work,
/// ).unwrap();
/// assert_eq!(length, Some(2));
/// assert_eq!(&out[..2], &[1, 1]);
/// ```
///
/// # How it fits
///
/// It combines two runs of the Berlekamp-Massey algorithm with the [Chinese remainder theorem](https://en.wikipedia.org/wiki/Chinese_remainder_theorem) and then checks the rule exactly. It builds on [`berlekamp_massey`](fn@crate::berlekamp_massey); use [`linear_recurrence_nth`](crate::linear_recurrence_nth) to get more terms from the rule.
///
/// # See also
///
/// - [`berlekamp_massey`]: infer coefficients over a chosen prime field.
/// - [`crate::linear_recurrence_nth`]: evaluate a known integer recurrence.
/// - [`crate::linear_recurrence_nth_mod`]: evaluate a recurrence modulo a prime.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` and `work` are unspecified: they can hold partial
/// values. Read `out` only after `Ok`.
pub fn guess_linear_recurrence(
    seq: &[i128],
    out: &mut [i128],
    work: &mut [u64],
) -> Result<Option<usize>, Error> {
    let size = seq.len();
    check_len("out", out.len(), size)?;
    let need = size
        .checked_mul(5)
        .and_then(|n| n.checked_add(2))
        .ok_or_else(|| invalid("work", "required length is too large"))?;
    check_len("work", work.len(), need)?;
    let (reduced, rest) = work.split_at_mut(size);
    let (coefficients, rest) = rest.split_at_mut(size);
    let (scratch, saved) = rest.split_at_mut(2 * size + 2);
    reduce(seq, P1, reduced)?;
    let length = berlekamp_massey(reduced, P1, coefficients, scratch)?;
    if length > size / 2 {
        return Ok(None);
    }
    for (slot, &value) in saved.iter_mut().zip(coefficients.iter()).take(length) {
        *slot = value;
    }
    reduce(seq, P2, reduced)?;
    if berlekamp_massey(reduced, P2, coefficients, scratch)? != length {
        return Ok(None);
    }
    let inverse = pow_mod(P1 % P2, P2 - 2, P2);
    for (slot, (&r1, &r2)) in out
        .iter_mut()
        .zip(saved.iter().zip(coefficients.iter()))
        .take(length)
    {
        *slot = lift(r1, r2, inverse);
    }
    let (found, _) = out.split_at_mut(length);
    Ok(verify(seq, found)?.then_some(length))
}

fn reduce(seq: &[i128], prime: u64, reduced: &mut [u64]) -> Result<(), Error> {
    for (slot, &value) in reduced.iter_mut().zip(seq) {
        // The Euclidean remainder is nonnegative and strictly below prime.
        *slot = u64::try_from(value.rem_euclid(i128::from(prime)))
            .map_err(|_| overflow("modular remainder does not fit u64"))?;
    }
    Ok(())
}

fn lift(r1: u64, r2: u64, inverse: u64) -> i128 {
    let residue = r1 % P2;
    let difference = if r2 >= residue {
        r2 - residue
    } else {
        P2 - (residue - r2)
    };
    // Every intermediate is below P1 * P2 < 2^92, hence fits i128.
    let modulus = i128::from(P1) * i128::from(P2);
    let value = i128::from(r1) + i128::from(P1) * i128::from(mul_mod(difference, inverse, P2));
    if value > modulus / 2 {
        value - modulus
    } else {
        value
    }
}

fn verify(seq: &[i128], coefficients: &[i128]) -> Result<bool, Error> {
    for (i, &value) in seq.iter().enumerate().skip(coefficients.len()) {
        let mut sum = 0_i128;
        for (&coefficient, &term) in coefficients.iter().zip(seq.iter().take(i).rev()) {
            let product = coefficient
                .checked_mul(term)
                .ok_or_else(|| overflow(REASON))?;
            sum = sum.checked_add(product).ok_or_else(|| overflow(REASON))?;
        }
        if sum != value {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{P1, P2, lift, pow_mod, verify};
    use crate::Error;

    #[test]
    fn crt_symmetric_boundaries() {
        let inverse = pow_mod(P1 % P2, P2 - 2, P2);
        let half = i128::from(P1) * i128::from(P2) / 2;
        for value in [0, 1, -1, half, -half] {
            let r1 = u64::try_from(value.rem_euclid(i128::from(P1))).unwrap();
            let r2 = u64::try_from(value.rem_euclid(i128::from(P2))).unwrap();
            assert_eq!(lift(r1, r2, inverse), value);
        }
    }

    #[test]
    fn exact_check_overflow_and_early_mismatch() {
        assert!(matches!(
            verify(&[i128::MAX, 0], &[2]),
            Err(Error::Overflow { .. })
        ));
        // Each product fits, but their sum overflows before the final cancellation.
        assert!(matches!(
            verify(&[i128::MAX, 1, i128::MAX, 0], &[1, 1, -1]),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(verify(&[1, 0, i128::MAX], &[2]), Ok(false));
        assert_eq!(verify(&[], &[]), Ok(true));
    }
}
