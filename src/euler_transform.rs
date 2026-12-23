//! The Euler transform of an i128 sequence and its inverse.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented. Row `EULER-TRANSFORM` writes this module and its test file `tests/euler_transform.rs`,
//! and sets `status: implemented` in the spec file named below.
//! The functions use only caller-provided storage.
//!
//! OEIS references (A-numbers only; no OEIS data is used): none (a transform; `a_k = 1` for all `k` gives the partition numbers A000041).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn euler_transform(a: &[i128], out: &mut [i128], work: &mut [i128]) -> Result<(), Error>
//! pub fn inverse_euler_transform(b: &[i128], out: &mut [i128], work: &mut [i128]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/euler_transform.yaml` | `euler_transform`, `inverse_euler_transform` | `values.tsv` |
//!
//! Input rules and results:
//! Indexes from 1: `a[0] = a_1`, `out[0] = b_1`. `1 + sum b_n x^n = product over k of
//! (1 - x^k)^(-a_k)`. Checks in this order: `out.len() < len` (name `out`), `work.len() < len`
//! (name `work`), where `len` is the input length. Overflow rule: every product, sum and
//! difference below is a checked i128 step in the order given; the first that does not fit is
//! `Error::Overflow`. Each division by n is exact (the Euler transform maps integer sequences
//! to integer sequences both ways).
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! euler_transform:         c_k = sum over d | k, d ascending, of d * a_d  (work[k - 1] = c_k)
//!                          b_n = (c_n + sum over k = 1..n - 1 ascending of c_k * b_(n-k)) / n
//! inverse_euler_transform: c_n = n * b_n - sum over k = 1..n - 1 ascending of c_k * b_(n-k)
//!                          (start with n * b_n, subtract each product; work[n - 1] = c_n)
//!                          a_n = (sum over d | n, d ascending, of mu(n / d) c_d) / n
//!                          (skip mu = 0; for mu = -1 negate c_d with checked_neg, then
//!                          add it, checked)
//! mu: a private helper by trial division.
//! ```

use crate::error::{Error, check_len, overflow};

const REASON: &str = "Euler transform intermediate does not fit i128";

/// The Moebius function by trial division, for positive integers.
fn mu(mut n: usize) -> i128 {
    let mut sign = 1;
    let mut p = 2;
    while p <= n / p {
        if n % p == 0 {
            n /= p;
            sign = -sign;
            if n % p == 0 {
                return 0;
            }
        }
        p += 1;
    }
    if n > 1 { -sign } else { sign }
}

/// Reads a term at its one-based index.
fn at(values: &[i128], n: usize) -> Result<i128, Error> {
    values.get(n - 1).copied().ok_or(overflow(REASON))
}

/// Euler transform defined by `1 + sum b_n x^n = product (1-x^k)^(-a_k)`.
/// For all-one input this gives the partition numbers (OEIS A000041).
///
/// # Usage
///
/// Use it to get `b` from the exponents `a` of the product; use [`inverse_euler_transform`]
/// to go from `b` back to `a`.
/// `a` holds integers, indexed from 1 (`a[0]` is `a_1`); `out` gets `b_1` at `out[0]`.
/// `out` and `work` must each be at least as long as `a`; entries of `out` past that stay.
/// Common mistakes: putting a term of index 0 in `a[0]` or expecting `b_0 = 1` in `out`;
/// passing a `work` shorter than the input.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for short `out` (name `out`), then short `work`
/// (name `work`).
/// Returns [`Error::Overflow`] at the first checked intermediate that exceeds `i128`.
///
/// Checked steps, in this order (the first that fails is the error):
/// 1. `out.len() < a.len()`: `Error::InvalidInput` (name `out`).
/// 2. `work.len() < a.len()`: `Error::InvalidInput` (name `work`).
/// 3. For `k = 1..=len` ascending, for each divisor `d` of `k` ascending: the product
///    `d * a_d`, then the sum into `c_k`; a step that does not fit is `Error::Overflow`.
/// 4. For `n = 1..=len` ascending, for `k = 1..n - 1` ascending: the product
///    `c_k * b_(n-k)`, then the sum; a step that does not fit is `Error::Overflow`.
///    The exact division by `n` cannot overflow.
///
/// Buffer state after an error: after `Error::InvalidInput`, `out` and `work` are unchanged.
/// After `Error::Overflow`, the first `a.len()` entries of `out` and `work` can hold partial
/// values and are unspecified; entries past `a.len()` are unchanged.
///
/// Floating-point accuracy: not applicable; exact integer arithmetic.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::euler_transform;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0; 4];
///     euler_transform(&[1; 4], &mut out, &mut [0; 4])?;
///     assert_eq!(out, [1, 2, 3, 5]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It applies the [Euler transform](https://en.wikipedia.org/wiki/Euler_transform) with sums over divisors and exact divisions. [`inverse_euler_transform`] undoes it; [`partitions_into`](crate::partitions_into) gives the partition numbers without an input slice.
///
/// # See also
///
/// - [`inverse_euler_transform`]: the inverse, from `b` to `a`.
/// - [`partitions_into`](crate::partitions_into): `p(n)` directly, the all-ones case with `p(0)`.
/// - [`binomial_transform`](crate::binomial_transform): a transform with binomial weights.
/// - [`mobius_transform`](crate::mobius_transform): a transform over the divisors.
pub fn euler_transform(a: &[i128], out: &mut [i128], work: &mut [i128]) -> Result<(), Error> {
    check_len("out", out.len(), a.len())?;
    check_len("work", work.len(), a.len())?;
    for (k, slot) in (1_usize..).zip(work.iter_mut().take(a.len())) {
        let mut sum = 0_i128;
        for (d, &value) in (1..=k).zip(a) {
            if k % d == 0 {
                let d = i128::try_from(d).map_err(|_| overflow(REASON))?;
                let product = d.checked_mul(value).ok_or(overflow(REASON))?;
                sum = sum.checked_add(product).ok_or(overflow(REASON))?;
            }
        }
        *slot = sum;
    }
    for n in 1..=a.len() {
        let mut sum = at(work, n)?;
        for k in 1..n {
            let product = at(work, k)?
                .checked_mul(at(out, n - k)?)
                .ok_or(overflow(REASON))?;
            sum = sum.checked_add(product).ok_or(overflow(REASON))?;
        }
        let divisor = i128::try_from(n).map_err(|_| overflow(REASON))?;
        if let Some(slot) = out.get_mut(n - 1) {
            *slot = sum / divisor;
        }
    }
    Ok(())
}

/// Inverts the Euler product transform to recover its integer exponents.
/// The partition numbers (OEIS A000041) recover an all-one sequence.
///
/// # Usage
///
/// Use it to recover the exponents `a` from the series terms `b`; use [`euler_transform`]
/// to go from `a` to `b`.
/// `b` holds integers, indexed from 1 (`b[0]` is `b_1`); `out` gets `a_1` at `out[0]`.
/// `out` and `work` must each be at least as long as `b`; entries of `out` past that stay.
/// Common mistakes: including the leading `b_0 = 1` in `b` (for partition numbers start at
/// `p(1)`); passing a `work` shorter than the input.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for short `out` (name `out`), then short `work`
/// (name `work`).
/// Returns [`Error::Overflow`] at the first checked intermediate that exceeds `i128`.
///
/// Checked steps, in this order (the first that fails is the error):
/// 1. `out.len() < b.len()`: `Error::InvalidInput` (name `out`).
/// 2. `work.len() < b.len()`: `Error::InvalidInput` (name `work`).
/// 3. For `n = 1..=len` ascending: the product `n * b_n`, then for `k = 1..n - 1` ascending
///    the product `c_k * b_(n-k)` and the difference; a step that does not fit is
///    `Error::Overflow`.
/// 4. For `n = 1..=len` ascending, for each divisor `d` of `n` ascending with
///    `mu(n / d) != 0`: the negation of `c_d` when `mu = -1`, then the sum; a step that does
///    not fit is `Error::Overflow`. The exact division by `n` cannot overflow.
///
/// Buffer state after an error: after `Error::InvalidInput`, `out` and `work` are unchanged.
/// After `Error::Overflow`, the first `b.len()` entries of `out` and `work` can hold partial
/// values and are unspecified; entries past `b.len()` are unchanged.
///
/// Floating-point accuracy: not applicable; exact integer arithmetic.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::inverse_euler_transform;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0; 4];
///     inverse_euler_transform(&[1, 2, 3, 5], &mut out, &mut [0; 4])?;
///     assert_eq!(out, [1; 4]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It reverses the [Euler transform](https://en.wikipedia.org/wiki/Euler_transform) with exact arithmetic and a Möbius inversion step. Apply it to the output of [`euler_transform`].
///
/// # See also
///
/// - [`euler_transform`]: the inverse, from `a` to `b`.
/// - [`partitions_into`](crate::partitions_into): makes the partition numbers used as input here.
/// - [`inverse_binomial_transform`](crate::inverse_binomial_transform): undoes the binomial transform.
/// - [`inverse_mobius_transform`](crate::inverse_mobius_transform): undoes the Moebius transform.
pub fn inverse_euler_transform(
    b: &[i128],
    out: &mut [i128],
    work: &mut [i128],
) -> Result<(), Error> {
    check_len("out", out.len(), b.len())?;
    check_len("work", work.len(), b.len())?;
    for (n, &value) in (1_usize..).zip(b) {
        let multiplier = i128::try_from(n).map_err(|_| overflow(REASON))?;
        let mut sum = multiplier.checked_mul(value).ok_or(overflow(REASON))?;
        for k in 1..n {
            let product = at(work, k)?
                .checked_mul(at(b, n - k)?)
                .ok_or(overflow(REASON))?;
            sum = sum.checked_sub(product).ok_or(overflow(REASON))?;
        }
        if let Some(slot) = work.get_mut(n - 1) {
            *slot = sum;
        }
    }
    for (n, slot) in (1_usize..).zip(out.iter_mut().take(b.len())) {
        let mut sum = 0_i128;
        for d in 1..=n {
            if n % d == 0 {
                let sign = mu(n / d);
                if sign != 0 {
                    let value = at(work, d)?;
                    let term = if sign == -1 {
                        value.checked_neg().ok_or(overflow(REASON))?
                    } else {
                        value
                    };
                    sum = sum.checked_add(term).ok_or(overflow(REASON))?;
                }
            }
        }
        *slot = sum / i128::try_from(n).map_err(|_| overflow(REASON))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::mu;

    #[test]
    fn moebius_detects_square_factors_and_parity() {
        for (n, expected) in [
            (1, 1),
            (2, -1),
            (4, 0),
            (6, 1),
            (30, -1),
            (49, 0),
            (101, -1),
        ] {
            assert_eq!(mu(n), expected);
        }
    }
}
