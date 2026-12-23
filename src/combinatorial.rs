//! Binomial coefficients, Catalan numbers, Bell numbers and the Stirling numbers of both kinds.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented. Row `COMBINATORIAL-NUMBERS` writes this module and its test file `tests/combinatorial.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A007318 (Pascal's triangle), A000108 (Catalan), A000110 (Bell), A008277 (Stirling numbers of the second kind), A008275 (Stirling numbers of the first kind, signed; this crate gives the absolute values).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn binomial<T: Uint>(n: u64, k: u64) -> Result<T, Error>
//! pub fn catalan<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn bell<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn stirling2<T: Uint>(n: u32, k: u32) -> Result<T, Error>
//! pub fn stirling1<T: Uint>(n: u32, k: u32) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/combinatorial.yaml` | `binomial`, `catalan`, `bell`, `stirling2`, `stirling1` | `values.tsv` |
//!
//! Input rules and results:
//! `binomial(n, k)` is 0 for `k > n`. `stirling2` and `stirling1` refuse `n > 65_535`:
//! `crate::error::invalid("n", ...)`. No other input is refused; a result above `T` is
//! `Error::Overflow` (convert with `crate::uint::fit`).
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! Every method below works in `u128` with checked operations, and every intermediate value
//! is at most the result, so an overflow of a step is an overflow of the result (no spurious
//! overflow); then `fit::<T>`.
//!
//! binomial(n, k):  k > n: 0.  k = min(k, n - k);  r = 1;
//!                  for i in 1..=k: r = crate::arith::checked_mul_div(r, n - k + i, i)
//!                  (r is C(n - k + i, i) after step i: exact, and at most the result)
//! catalan(n):      c = 1; for m in 1..=n: c = checked_mul_div(c, 4 m - 2, m + 1)
//!                  (C(m) = C(m - 1) (4 m - 2) / (m + 1)); n > 1000: Overflow at once
//! bell(n):         the Bell triangle: row 0 = [1]; row m + 1 starts with the last entry of
//!                  row m, then each entry is the one before plus the entry above it.
//!                  Bell(0) = 1; for n >= 1 Bell(n) = the LAST entry of row n - 1: build
//!                  rows 0..=n - 1 only (their entries are at most Bell(n); row n would
//!                  reach Bell(n + 1) and overflow too early). Bell(n) does not fit u128
//!                  for n >= 64 (Overflow at once); keep the row in a stack array
//!                  [u128; 64]; stop at the first overflow.
//! stirling2(n, k): k > n: 0.  k = 0: [n = 0].  k = 1: 1.  k >= 2 and n - k >= 128:
//!                  Overflow (S2(n, k) >= S2(n - k + 2, 2) = 2^(n-k+1) - 1 > u128::MAX).
//!                  Else the band w[d] = S2(j + d, j), d = 0..=n - k, in [u128; 128]:
//!                  start w = [1, 0, 0, ...] (j = 0); for j in 1..=k, for d in 0..=n - k:
//!                  w[d] = w[d] + j * w[d - 1] (w[d - 1] already new; d = 0: w[0] = 1);
//!                  result w[n - k].
//! stirling1(n, k): unsigned, c(n, k) = |s(n, k)|. k > n: 0.  k = 0: [n = 0].
//!                  n - k >= 35: Overflow (c(n, k) >= (n - k)! > u128::MAX).
//!                  Same band, w[d] = c(j + d, j): w[d] = w[d] + (j + d - 1) * w[d - 1].
//! ```

use crate::arith::checked_mul_div;
use crate::error::{Error, invalid, overflow};
use crate::uint::{Uint, fit};

const REASON: &str = "the number does not fit the output type";

/// The binomial coefficient `n! / (k! (n-k)!)` (OEIS A007318), zero for `k > n`.
///
/// # Usage
///
/// Count ways to choose `k` elements from `n` without order. Both are integer
/// counts in `0..=u64::MAX`; choose `T` as `u64` or `u128`. Use
/// [`stirling2`] for partitions into nonempty subsets instead. Choosing zero
/// elements gives one; `k > n` gives zero rather than an input error.
///
/// # Errors
/// Returns [`Error::Overflow`] if the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::binomial;
/// assert_eq!(binomial::<u64>(5, 2).unwrap(), 10);
/// ```
///
/// # How it fits
///
/// It computes the [binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient) with exact multiplications and divisions. [`factorial`](crate::factorial) counts orders, [`catalan`] is built from a binomial coefficient, and [`binomial_transform`](crate::binomial_transform) uses these coefficients as weights.
///
/// # See also
///
/// [`stirling2`] counts set partitions; [`catalan`] counts a different combinatorial family.
/// [`factorial`](crate::factorial) counts permutations of all elements.
pub fn binomial<T: Uint>(n: u64, k: u64) -> Result<T, Error> {
    if k > n {
        return fit(0, REASON);
    }
    let k = k.min(n - k);
    let mut r = 1;
    for i in 1..=k {
        r = checked_mul_div(r, u128::from(n - k + i), u128::from(i)).ok_or(overflow(REASON))?;
    }
    fit(r, REASON)
}

/// The Catalan number `C(2n,n)/(n+1)` (OEIS A000108).
///
/// # Usage
///
/// Compute the Catalan term at the integer index `0 <= n <= u32::MAX`,
/// with an exact `u64` or `u128` result. Use [`binomial`] for an ordinary
/// subset count instead. Index zero gives one. Large indices can overflow
/// even though they are valid inputs.
///
/// # Errors
/// Returns [`Error::Overflow`] if the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::catalan;
/// assert_eq!(catalan::<u64>(3).unwrap(), 5);
/// ```
///
/// # How it fits
///
/// It computes a [Catalan number](https://en.wikipedia.org/wiki/Catalan_number) from the rule `C(m) = C(m-1) (4m-2) / (m+1)`. See [`binomial`] for the related coefficient, and [`bell`] and [`stirling2`] for other counts of groupings.
///
/// # See also
///
/// [`binomial`] computes the coefficient in the Catalan formula; [`bell`] counts set partitions.
pub fn catalan<T: Uint>(n: u32) -> Result<T, Error> {
    if n > 1000 {
        return Err(overflow(REASON));
    }
    let mut c = 1;
    for m in 1..=u128::from(n) {
        c = checked_mul_div(c, 4 * m - 2, m + 1).ok_or(overflow(REASON))?;
    }
    fit(c, REASON)
}

/// The number of partitions of an `n` element set (OEIS A000110).
///
/// # Usage
///
/// Count partitions of a set of `n` elements, where `0 <= n <= u32::MAX`.
/// Choose `T` as `u64` or `u128`; use [`stirling2`] to fix the number of
/// nonempty subsets. The empty set has one partition. These are set
/// partitions, not the integer partitions produced by
/// [`partitions_into`](crate::partitions_into).
///
/// # Errors
/// Returns [`Error::Overflow`] if the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::bell;
/// assert_eq!(bell::<u64>(3).unwrap(), 5);
/// ```
///
/// # How it fits
///
/// It builds the Bell triangle to get a [Bell number](https://en.wikipedia.org/wiki/Bell_number). The result is the sum of [`stirling2`] over all `k`. For sums of whole numbers, see [`partitions_into`](crate::partitions_into).
///
/// # See also
///
/// [`stirling2`] fixes the number of subsets;
/// [`partitions_into`](crate::partitions_into) counts integer partitions.
pub fn bell<T: Uint>(n: u32) -> Result<T, Error> {
    if n >= 64 {
        return Err(overflow(REASON));
    }
    let mut row = [0_u128; 64];
    if let Some(slot) = row.first_mut() {
        *slot = 1;
    }
    let mut last = 1;
    for m in 0..n.saturating_sub(1) {
        let mut left = last;
        for slot in row
            .iter_mut()
            .take(usize::try_from(m + 1).map_err(|_| overflow(REASON))?)
        {
            let above = *slot;
            *slot = left;
            left = left.checked_add(above).ok_or(overflow(REASON))?;
        }
        let end = row
            .get_mut(usize::try_from(m + 1).map_err(|_| overflow(REASON))?)
            .ok_or(overflow(REASON))?;
        *end = left;
        last = left;
    }
    fit(last, REASON)
}

/// The number of partitions into `k` nonempty subsets (OEIS A008277).
///
/// # Usage
///
/// Count partitions of an `n` element set into `k` nonempty subsets.
/// The integer counts satisfy `0 <= n <= 65_535` and `0 <= k <= u32::MAX`;
/// choose `T` as `u64` or `u128`. Use [`bell`] to count all subset counts.
/// For valid `n`, `k > n` gives zero; `k = 0` gives one only for `n = 0`.
/// Do not confuse set partitions with the permutation cycles of [`stirling1`].
///
/// # Errors
/// Returns [`Error::InvalidInput`] for `n > 65_535`, then [`Error::Overflow`]
/// if the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::stirling2;
/// assert_eq!(stirling2::<u64>(3, 2).unwrap(), 3);
/// ```
///
/// # How it fits
///
/// It computes a [Stirling number of the second kind](https://en.wikipedia.org/wiki/Stirling_numbers_of_the_second_kind) with a narrow band of exact sums. Summing it over all `k` gives [`bell`]; [`stirling1`] counts cycles instead of groups.
///
/// # See also
///
/// [`bell`] sums over subset counts; [`stirling1`] counts permutations by cycles.
pub fn stirling2<T: Uint>(n: u32, k: u32) -> Result<T, Error> {
    fit(stirling_band(n, k, false)?, REASON)
}

/// The unsigned Stirling number: permutations with `k` cycles (OEIS A008275).
///
/// # Usage
///
/// Count permutations of `n` elements with `k` cycles. The integer counts
/// satisfy `0 <= n <= 65_535` and `0 <= k <= u32::MAX`; choose `T` as
/// `u64` or `u128`. Use [`stirling2`] for partitions into subsets instead.
/// The result is unsigned, not the signed first-kind convention. For valid
/// `n`, `k > n` gives zero; `k = 0` gives one only for `n = 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for `n > 65_535`, then [`Error::Overflow`]
/// if the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::stirling1;
/// assert_eq!(stirling1::<u64>(3, 2).unwrap(), 3);
/// ```
///
/// # How it fits
///
/// It computes an unsigned [Stirling number of the first kind](https://en.wikipedia.org/wiki/Stirling_numbers_of_the_first_kind) with a narrow band of exact sums. Summing it over all `k` gives [`factorial`](crate::factorial); [`stirling2`] counts groups of a set.
///
/// # See also
///
/// [`stirling2`] counts set partitions;
/// [`factorial`](crate::factorial) sums permutations over all cycle counts.
pub fn stirling1<T: Uint>(n: u32, k: u32) -> Result<T, Error> {
    fit(stirling_band(n, k, true)?, REASON)
}

/// Evaluate the diagonal band, keeping only entries that contribute to the result.
fn stirling_band(n: u32, k: u32, first: bool) -> Result<u128, Error> {
    if n > 65_535 {
        return Err(invalid("n", "must be at most 65535"));
    }
    if k > n {
        return Ok(0);
    }
    if k == 0 {
        return Ok(u128::from(n == 0));
    }
    if !first && k == 1 {
        return Ok(1);
    }
    let width = n - k;
    if width >= if first { 35 } else { 128 } {
        return Err(overflow(REASON));
    }
    let mut work = [0_u128; 128];
    let width = usize::try_from(width).map_err(|_| overflow(REASON))?;
    let mut result = 1;
    for j in 1..=k {
        let mut previous = 1;
        for (d, slot) in (1_u128..).zip(work.iter_mut().take(width)) {
            let coefficient = if first {
                u128::from(j) + d - 1
            } else {
                u128::from(j)
            };
            *slot = coefficient
                .checked_mul(previous)
                .and_then(|v| slot.checked_add(v))
                .ok_or(overflow(REASON))?;
            previous = *slot;
        }
        result = previous;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_checks_domain_before_special_cases() {
        assert!(matches!(
            stirling_band(65_536, 0, false),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert_eq!(stirling_band(65_535, 65_535, true), Ok(1));
        assert_eq!(stirling_band(65_535, 1, false), Ok(1));
        assert!(stirling_band(37, 2, true).is_err());
        assert!(stirling_band(130, 2, false).is_err());
    }
}
