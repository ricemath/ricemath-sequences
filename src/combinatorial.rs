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

use crate::arith::{checked_mul_div, gcd};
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

/// Largest index that the named-number functions try; above it the result needs more than 128 bits.
const NAMED_MAX: u32 = 200;

/// The sum of `binomial(top(k), 2 k) C_k` over `k = 0..=last`, in `u128` with checked operations.
fn catalan_binomial_sum(n: u32, plus_k: bool, last: u32) -> Result<u128, Error> {
    let (sum, carry) = catalan_binomial_sum_wide(n, plus_k, last)?;
    if carry {
        Err(overflow(REASON))
    } else {
        Ok(sum)
    }
}

/// Same sum with a 129th bit: `(low 128 bits, carry)`.
fn catalan_binomial_sum_wide(n: u32, plus_k: bool, last: u32) -> Result<(u128, bool), Error> {
    let mut sum: u128 = 0;
    let mut carries = 0u32;
    for k in 0..=last {
        let top = if plus_k {
            u64::from(n) + u64::from(k)
        } else {
            u64::from(n)
        };
        let b = binomial::<u128>(top, 2 * u64::from(k))?;
        let c = catalan::<u128>(k)?;
        let term = b.checked_mul(c).ok_or(overflow(REASON))?;
        let (s, c) = sum.overflowing_add(term);
        sum = s;
        carries += u32::from(c);
    }
    if carries > 1 {
        return Err(overflow(REASON));
    }
    Ok((sum, carries == 1))
}

/// The Motzkin number `sum_k binomial(n, 2k) C_k` (1, 1, 2, 4, 9, 21, 51, ...), `C_k` the Catalan number.
///
/// # Usage
///
/// Count the lattice paths of length `n` with steps up, level and down that stay at or above
/// the start and end at the start. `n` is a count in `0..=u32::MAX`; choose `T` as `u64` or `u128`.
/// The sum is exact; there is no unit and no tolerance.
///
/// # Errors
/// Returns [`Error::Overflow`] if the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::combinatorial::motzkin;
/// assert_eq!(motzkin::<u64>(5).unwrap(), 21);
/// ```
///
/// # How it fits
///
/// It sums [`binomial`] and [`catalan`] terms with checked operations. [`schroeder_large`] has the same form with a different binomial.
///
/// # See also
///
/// [`catalan`] counts paths without level steps; [`schroeder_large`] allows double level steps.
pub fn motzkin<T: Uint>(n: u32) -> Result<T, Error> {
    if n > NAMED_MAX {
        return Err(overflow(REASON));
    }
    fit(catalan_binomial_sum(n, false, n / 2)?, REASON)
}

/// The large Schroeder number `sum_{k=0..n} binomial(n+k, 2k) C_k` (1, 2, 6, 22, 90, 394, ...).
///
/// # Usage
///
/// Count the lattice paths from `(0,0)` to `(n,n)` with steps east, north and diagonal that stay
/// on or below the diagonal. `n` is a count in `0..=u32::MAX`; choose `T` as `u64` or `u128`.
/// The sum is exact; there is no unit and no tolerance.
///
/// # Errors
/// Returns [`Error::Overflow`] if the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::combinatorial::schroeder_large;
/// assert_eq!(schroeder_large::<u64>(3).unwrap(), 22);
/// ```
///
/// # How it fits
///
/// It sums [`binomial`] and [`catalan`] terms with checked operations; [`schroeder_small`] is half of it.
///
/// # See also
///
/// [`schroeder_small`] halves the value; [`motzkin`] is a related path count.
pub fn schroeder_large<T: Uint>(n: u32) -> Result<T, Error> {
    if n > NAMED_MAX {
        return Err(overflow(REASON));
    }
    fit(catalan_binomial_sum(n, true, n)?, REASON)
}

/// The small Schroeder number: half of [`schroeder_large`] for `n >= 1`, and 1 for `n = 0`.
///
/// # Usage
///
/// Same input as [`schroeder_large`]: a count `n` in `0..=u32::MAX`, with `T` as `u64` or `u128`.
/// The sequence starts 1, 1, 3, 11, 45, 197. There is no unit and no tolerance.
///
/// # Errors
/// Returns [`Error::Overflow`] if the result, or a term of the sum, does not fit `T` (or `u128`).
///
/// # Examples
/// ```
/// use ricemath_sequences::combinatorial::schroeder_small;
/// assert_eq!(schroeder_small::<u64>(3).unwrap(), 11);
/// ```
///
/// # How it fits
///
/// It halves the exact sum of [`schroeder_large`].
///
/// # See also
///
/// [`schroeder_large`] is the double of this value for `n >= 1`.
pub fn schroeder_small<T: Uint>(n: u32) -> Result<T, Error> {
    if n > NAMED_MAX {
        return Err(overflow(REASON));
    }
    if n == 0 {
        return fit(1, REASON);
    }
    // The large number is even for n >= 1; halve it with its 129th bit.
    let (low, carry) = catalan_binomial_sum_wide(n, true, n)?;
    fit((low >> 1) | (u128::from(carry) << 127), REASON)
}

/// The number of work entries (`u128`) that [`zigzag`] needs for index `n`.
///
/// # Usage
///
/// Allocate a slice of this length for [`zigzag`], [`bernoulli`] (index `n`) or [`genocchi`]
/// (index `n`). It counts entries, not bytes, and returns `2 (n + 1)`, saturating.
///
/// # Examples
/// ```
/// use ricemath_sequences::combinatorial::zigzag_work_len;
/// assert_eq!(zigzag_work_len(4), 10);
/// ```
///
/// # See also
///
/// [`zigzag`] uses this work length.
#[must_use]
pub fn zigzag_work_len(n: u32) -> usize {
    usize::try_from(n).map_or(usize::MAX, |m| m.saturating_add(1).saturating_mul(2))
}

/// The Euler zigzag number (alternating permutations): 1, 1, 1, 2, 5, 16, 61, 272, ...
///
/// # Usage
///
/// `n` is a count in `0..=u32::MAX`. `work` is memory of the caller with at least
/// [`zigzag_work_len`]`(n)` entries; its content is overwritten. Choose `T` as `u64` or `u128`.
/// The result is exact; there is no unit and no tolerance.
///
/// # Errors
/// Returns [`Error::Overflow`] if the result does not fit `T` (checked first for `n > 200`),
/// and [`Error::InvalidInput`] (`work`) if `work` is shorter than [`zigzag_work_len`]`(n)`.
///
/// # Examples
/// ```
/// use ricemath_sequences::combinatorial::zigzag;
/// let mut work = [0u128; 12];
/// assert_eq!(zigzag::<u64>(5, &mut work).unwrap(), 16);
/// ```
///
/// # How it fits
///
/// It builds the Seidel triangle row by row. [`bernoulli`] and [`genocchi`] use it.
///
/// # See also
///
/// [`bernoulli`] and [`genocchi`] are whole-number links of this sequence.
pub fn zigzag<T: Uint>(n: u32, work: &mut [u128]) -> Result<T, Error> {
    fit(zigzag_u128(n, work)?, REASON)
}

fn zigzag_u128(n: u32, work: &mut [u128]) -> Result<u128, Error> {
    if n > NAMED_MAX {
        return Err(overflow(REASON));
    }
    let width = usize::try_from(n).map_err(|_| overflow(REASON))? + 1;
    if work.len() < 2 * width {
        return Err(invalid("work", "work needs 2 (n + 1) entries"));
    }
    let (first, rest) = work.split_at_mut(width);
    let mut prev: &mut [u128] = first;
    let mut cur: &mut [u128] = rest.split_at_mut(width).0;
    if let Some(v) = prev.first_mut() {
        *v = 1;
    }
    for m in 1..width {
        let mut sum: u128 = 0;
        if let Some(v) = cur.first_mut() {
            *v = 0;
        }
        for (c, p) in cur.iter_mut().skip(1).zip(prev.iter().take(m).rev()) {
            sum = sum.checked_add(*p).ok_or(overflow(REASON))?;
            *c = sum;
        }
        core::mem::swap(&mut prev, &mut cur);
    }
    prev.get(width - 1).copied().ok_or(overflow(REASON))
}

/// The Bernoulli number `B_n` as a reduced fraction `(numerator, denominator)`, `B_1 = -1/2`.
///
/// # Usage
///
/// `n` is an index in `0..=u32::MAX`; `work` has at least [`zigzag_work_len`]`(n)` entries
/// (the call overwrites it). The denominator is positive; the numerator has the sign of `B_n`.
/// For even `n >= 2` it uses `B_n = (-1)^(n/2+1) n zigzag(n-1) / (2^n (2^n - 1))`; odd `n >= 3` give `0/1`.
/// The result is exact; there is no unit and no tolerance. `B_16 = -3617/510`.
///
/// # Errors
/// Returns [`Error::Overflow`] if `n >= 64` or an intermediate does not fit `u128`
/// (the whole-number link needs `n * zigzag(n-1)` in `u128`), and [`Error::InvalidInput`]
/// (`work`) if `work` is too short.
///
/// # Examples
/// ```
/// use ricemath_sequences::combinatorial::bernoulli;
/// let mut work = [0u128; 40];
/// assert_eq!(bernoulli(16, &mut work).unwrap(), (-3617, 510));
/// ```
///
/// # How it fits
///
/// It reduces the zigzag link with a gcd. [`genocchi`] is `2 (1 - 2^n) B_n`.
///
/// # See also
///
/// [`zigzag`] gives the numerator source; [`genocchi`] gives whole-number multiples.
pub fn bernoulli(n: u32, work: &mut [u128]) -> Result<(i128, u128), Error> {
    if n == 0 {
        return Ok((1, 1));
    }
    if n == 1 {
        return Ok((-1, 2));
    }
    if n % 2 == 1 {
        return Ok((0, 1));
    }
    if n >= 64 {
        return Err(overflow(REASON));
    }
    let z = zigzag_u128(n - 1, work)?;
    let num = z.checked_mul(u128::from(n)).ok_or(overflow(REASON))?;
    let p = 1u128 << n;
    let den = p.checked_mul(p - 1).ok_or(overflow(REASON))?;
    let g = gcd(num, den);
    let (num, den) = (num / g, den / g);
    let signed = i128::try_from(num).map_err(|_| overflow(REASON))?;
    Ok((if (n / 2) % 2 == 1 { signed } else { -signed }, den))
}

/// The Genocchi number `G_n = 2 (1 - 2^n) B_n`: 1, -1, 0, 1, 0, -3, 0, 17 for `n = 1..=8`.
///
/// # Usage
///
/// `n` is an index in `0..=u32::MAX` (`G_0 = 0`); `work` has at least [`zigzag_work_len`]`(n)`
/// entries (overwritten). Odd `n >= 3` give 0. For even `n` it uses
/// `G_n = (-1)^(n/2) n zigzag(n-1) / 2^(n-1)`, an exact division. No unit, no tolerance.
///
/// # Errors
/// Returns [`Error::Overflow`] if `n * zigzag(n-1)` or the result does not fit, and
/// [`Error::InvalidInput`] (`work`) if `work` is too short.
///
/// # Examples
/// ```
/// use ricemath_sequences::combinatorial::genocchi;
/// let mut work = [0u128; 20];
/// assert_eq!(genocchi(8, &mut work).unwrap(), 17);
/// ```
///
/// # How it fits
///
/// It is a whole-number multiple of [`bernoulli`], built from [`zigzag`].
///
/// # See also
///
/// [`bernoulli`] is the fraction; [`zigzag`] is the base sequence.
pub fn genocchi(n: u32, work: &mut [u128]) -> Result<i128, Error> {
    if n == 0 {
        return Ok(0);
    }
    if n == 1 {
        return Ok(1);
    }
    if n % 2 == 1 {
        return Ok(0);
    }
    let z = zigzag_u128(n - 1, work)?;
    let num = z.checked_mul(u128::from(n)).ok_or(overflow(REASON))?;
    let shift = n - 1;
    let mag = if shift >= 128 { 0 } else { num >> shift };
    let signed = i128::try_from(mag).map_err(|_| overflow(REASON))?;
    Ok(if (n / 2) % 2 == 1 { -signed } else { signed })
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
