//! Factorials, double factorials, derangements and the figurate (polygonal and pyramidal) numbers, with membership of the polygonal numbers.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented. Row `FACTORIALS-AND-FIGURATE-NUMBERS` writes this module and its test file `tests/elementary.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A000142 (factorials), A006882 (double factorials), A000166 (derangements); the polygonal numbers are a family (no one A-number).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn factorial<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn double_factorial<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn subfactorial<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn polygonal<T: Uint>(s: u32, n: u64) -> Result<T, Error>
//! pub fn pyramidal<T: Uint>(s: u32, n: u64) -> Result<T, Error>
//! pub fn polygonal_index(s: u32, x: u64) -> Result<Option<u64>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/elementary.yaml` | `factorial`, `double_factorial`, `subfactorial`, `polygonal`, `pyramidal`, `polygonal_index` | `values.tsv` |
//!
//! Input rules and results:
//! `polygonal`, `pyramidal` and `polygonal_index` refuse `s < 3`:
//! `crate::error::invalid("s", ...)`. A result above `T` is `Error::Overflow`.
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! All in u128 with checked operations; every intermediate value is at most the result.
//!
//! factorial(n):        product 2 * 3 * ... * n, stop at the first overflow (0! = 1)
//! double_factorial(n): n (n - 2) (n - 4) ... down to 1 or 2 (0!! = 1); multiply from the
//!                      small end (2 or 1 upward) so that each partial product is at most
//!                      the result
//! subfactorial(n):     !0 = 1, !n = n * !(n - 1) + (-1)^n, n = 1, 2, ...: for an odd n
//!                      compute n * !(n - 1) - 1 as (n * !(n - 1)) checked, then - 1 (the
//!                      product is !n + 1; it overflows only when !n = u128::MAX, which no n
//!                      gives)
//! polygonal(s, n):     P(s, n) = n + (s - 2) * T where T = n (n - 1) / 2 (halve the even
//!                      factor first); s = 3 gives the triangular numbers, s = 4 the squares
//! pyramidal(s, n):     sum of P(s, i), i = 0..=n = C(n + 1, 2) + (s - 2) C(n + 1, 3);
//!                      C(n + 1, 3) = (n + 1) n (n - 1) / 6: divide by 2 and by 3 out of the
//!                      factors that hold them before the products
//! polygonal_index(s, x): x = 0: Some(0). Else d = (s - 4)^2 + 8 (s - 2) x in u128 (exact:
//!                      s < 2^32, x < 2^64), r = crate::arith::isqrt(d); Some(n) with
//!                      n = (r + s - 4) / (2 (s - 2)) when r * r = d and the division is
//!                      exact, else None. For s = 3 the term s - 4 is -1: use signed i128.
//! ```

use crate::arith::{checked_mul_div, isqrt};
use crate::error::{Error, invalid, overflow};
use crate::uint::{Uint, fit};

const REASON: &str = "the term does not fit the output type";

/// The factorial `n! = 1 * 2 * ... * n`, with `0! = 1` (OEIS A000142).
///
/// # Usage
///
/// Count permutations of `n` elements, an integer count in `0..=u32::MAX`.
/// Choose `T` as `u64` or `u128`; `20!` is the last fitting `u64` term,
/// and `34!` the last fitting `u128` term. Use [`double_factorial`] for
/// products with step two. The empty product `0!` is one.
///
/// # Errors
/// Returns [`Error::Overflow`] when the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::factorial;
/// assert_eq!(factorial::<u64>(5).unwrap(), 120);
/// ```
///
/// # How it fits
///
/// It multiplies the numbers up to `n` to get the [factorial](https://en.wikipedia.org/wiki/Factorial). [`binomial`](crate::binomial) divides out the order, [`double_factorial`] skips every second factor, and [`subfactorial`] counts the orders with no fixed place.
///
/// # See also
///
/// [`double_factorial`] multiplies every other factor; [`subfactorial`] counts derangements.
/// [`binomial`](crate::binomial) counts choices without order.
pub fn factorial<T: Uint>(n: u32) -> Result<T, Error> {
    let mut value = 1_u128;
    for k in 2..=n {
        value = value.checked_mul(u128::from(k)).ok_or(overflow(REASON))?;
    }
    fit(value, REASON)
}

/// The product `n (n - 2) ...`, with `0!! = 1` (OEIS A006882).
///
/// # Usage
///
/// Multiply every other integer down from `n`, with `0 <= n <= u32::MAX`.
/// Choose `T` as `u64` or `u128`. Use [`factorial`] to include every factor.
/// The double factorial is not the factorial applied twice; `0!!` and `1!!`
/// are both one. Negative arguments are outside this unsigned API.
///
/// # Errors
/// Returns [`Error::Overflow`] when the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::double_factorial;
/// assert_eq!(double_factorial::<u64>(6).unwrap(), 48);
/// ```
///
/// # How it fits
///
/// It computes the [double factorial](https://en.wikipedia.org/wiki/Double_factorial) `n!!`. Compare [`factorial`], which uses every factor.
///
/// # See also
///
/// [`factorial`] includes every positive factor; [`subfactorial`] counts derangements.
pub fn double_factorial<T: Uint>(n: u32) -> Result<T, Error> {
    let mut value = 1_u128;
    for k in ((2 - n % 2)..=n).step_by(2) {
        value = value.checked_mul(u128::from(k)).ok_or(overflow(REASON))?;
    }
    fit(value, REASON)
}

/// The derangement count `!n = n !(n - 1) + (-1)^n`, `!0 = 1` (OEIS A000166).
///
/// # Usage
///
/// Count permutations of `n` elements with no fixed points, for the integer
/// count `0 <= n <= u32::MAX`. Choose `T` as `u64` or `u128`; use
/// [`factorial`] to include permutations with fixed points. The empty set
/// has one derangement; a one-element set has none.
///
/// # Errors
/// Returns [`Error::Overflow`] when the result does not fit `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::subfactorial;
/// assert_eq!(subfactorial::<u64>(4).unwrap(), 9);
/// ```
///
/// # How it fits
///
/// It counts the [derangements](https://en.wikipedia.org/wiki/Derangement) of `n` things with the rule `!n = n !(n-1) + (-1)^n`. It is a part of [`factorial`]; [`stirling1`](crate::stirling1) counts permutations by their cycles.
///
/// # See also
///
/// [`factorial`] counts all permutations;
/// [`stirling1`](crate::stirling1) counts permutations by number of cycles.
pub fn subfactorial<T: Uint>(n: u32) -> Result<T, Error> {
    let mut value = 1_u128;
    for k in 1..=n {
        let product = value.checked_mul(u128::from(k)).ok_or(overflow(REASON))?;
        value = if k % 2 == 0 {
            product.checked_add(1)
        } else {
            product.checked_sub(1)
        }
        .ok_or(overflow(REASON))?;
    }
    fit(value, REASON)
}

/// Checks the number of sides before any arithmetic.
fn check_sides(s: u32) -> Result<(), Error> {
    if s < 3 {
        Err(invalid("s", "must be at least 3"))
    } else {
        Ok(())
    }
}

/// The exact binomial coefficient `C(n, 2)`, halving before multiplication.
fn pairs(n: u128) -> Option<u128> {
    if n == 0 {
        return Some(0);
    }
    checked_mul_div(n, n - 1, 2)
}

/// The exact binomial coefficient `C(n + 1, 3)`, reducing before multiplication.
fn triples(n: u128) -> Option<u128> {
    if n == 0 {
        return Some(0);
    }
    let mut factors = [n.checked_add(1)?, n, n - 1];
    for divisor in [2, 3] {
        if let Some(factor) = factors.iter_mut().find(|f| **f % divisor == 0) {
            *factor /= divisor;
        }
    }
    factors.into_iter().try_fold(1_u128, u128::checked_mul)
}

/// The polygonal number `P(s, n) = n + (s - 2) n (n - 1) / 2`.
/// This family has no single OEIS A-number.
///
/// # Usage
///
/// Compute the term at integer index `0 <= n <= u64::MAX` for a polygon
/// with `3 <= s <= u32::MAX` sides. Choose `T` as `u64` or `u128`.
/// Use [`pyramidal`] to sum layers, or [`polygonal_index`] to find an index.
/// Index zero gives zero; three sides gives triangular numbers and four
/// gives squares. The side count is required even when `n = 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for `s < 3`, then [`Error::Overflow`] if the result exceeds `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::polygonal;
/// assert_eq!(polygonal::<u64>(4, 5).unwrap(), 25);
/// ```
///
/// # How it fits
///
/// It evaluates the closed formula of the [polygonal numbers](https://en.wikipedia.org/wiki/Polygonal_number). [`polygonal_index`] is the reverse, and [`pyramidal`] sums the layers.
///
/// # See also
///
/// [`polygonal_index`] tests membership and finds the index; [`pyramidal`] sums polygonal layers.
pub fn polygonal<T: Uint>(s: u32, n: u64) -> Result<T, Error> {
    check_sides(s)?;
    let n = u128::from(n);
    let value = pairs(n)
        .and_then(|v| v.checked_mul(u128::from(s - 2)))
        .and_then(|v| v.checked_add(n))
        .ok_or(overflow(REASON))?;
    fit(value, REASON)
}

/// The pyramidal number `sum(P(s, i), i = 0..=n)`.
/// This family has no single OEIS A-number.
///
/// # Usage
///
/// Sum polygonal layers through integer index `0 <= n <= u64::MAX`,
/// with `3 <= s <= u32::MAX` sides per layer. Choose `T` as `u64` or
/// `u128`; use [`polygonal`] for a single layer. Index zero gives zero.
/// The side count is required even for an empty pyramid; `n` is the final
/// layer index, not the number of sides.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for `s < 3`, then [`Error::Overflow`] if the result exceeds `T`.
///
/// # Examples
/// ```
/// use ricemath_sequences::pyramidal;
/// assert_eq!(pyramidal::<u64>(4, 3).unwrap(), 14);
/// ```
///
/// # How it fits
///
/// It sums the layers of [polygonal numbers](https://en.wikipedia.org/wiki/Polygonal_number) with a closed formula. Each layer is a [`polygonal`] number.
///
/// # See also
///
/// [`polygonal`] computes one layer; [`polygonal_index`] finds a polygonal term's index.
pub fn pyramidal<T: Uint>(s: u32, n: u64) -> Result<T, Error> {
    check_sides(s)?;
    let n = u128::from(n);
    let base = pairs(n + 1).ok_or(overflow(REASON))?;
    let value = triples(n)
        .and_then(|v| v.checked_mul(u128::from(s - 2)))
        .and_then(|v| v.checked_add(base))
        .ok_or(overflow(REASON))?;
    fit(value, REASON)
}

/// Returns the index of `x` in the polygonal family, or `None` for a nonmember.
/// Zero has index zero. This family has no single OEIS A-number.
///
/// # Usage
///
/// Test whether the integer value `0 <= x <= u64::MAX` is polygonal for
/// `3 <= s <= u32::MAX` sides and recover its index. Use [`polygonal`]
/// to compute a value from an index instead. Zero has index zero. A
/// nonmember gives `Ok(None)`, not an error; invalid sides remain an error
/// even when `x = 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] when `s < 3`.
///
/// # Examples
/// ```
/// use ricemath_sequences::polygonal_index;
/// assert_eq!(polygonal_index(3, 10).unwrap(), Some(4));
/// assert_eq!(polygonal_index(3, 11).unwrap(), None);
/// ```
///
/// # How it fits
///
/// It solves the formula of the [polygonal numbers](https://en.wikipedia.org/wiki/Polygonal_number) for `n` with an exact integer square root. It is the reverse of [`polygonal`]; [`fibonacci_index`](crate::fibonacci_index) does the same for Fibonacci numbers.
///
/// # See also
///
/// [`polygonal`] computes a term from its index; [`pyramidal`] sums polygonal layers.
pub fn polygonal_index(s: u32, x: u64) -> Result<Option<u64>, Error> {
    check_sides(s)?;
    if x == 0 {
        return Ok(Some(0));
    }
    // For the input widths, d < 2^100 and its root fits i128.
    let offset = i128::from(s) - 4;
    let square = offset.unsigned_abs().pow(2);
    let d = square + 8 * u128::from(s - 2) * u128::from(x);
    let root = isqrt(d);
    if root * root != d {
        return Ok(None);
    }
    let numerator = i128::try_from(root).map_err(|_| overflow(REASON))? + offset;
    let denominator = 2 * i128::from(s - 2);
    if numerator % denominator != 0 {
        return Ok(None);
    }
    Ok(u64::try_from(numerator / denominator).ok())
}

#[cfg(test)]
mod tests {
    use super::{pairs, triples};

    #[test]
    fn reduced_products_cover_zero_and_large_factors() {
        assert_eq!(pairs(0), Some(0));
        assert_eq!(triples(0), Some(0));
        assert_eq!(triples(1), Some(0));
        let n = 1_u128 << 33;
        assert_eq!(triples(n), Some((n / 2) * (n - 1) * ((n + 1) / 3)));
        assert_eq!(triples(u128::MAX), None);
    }
}
