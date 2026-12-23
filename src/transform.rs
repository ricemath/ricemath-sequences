//! The binomial transform and its inverse, and the Moebius transform and its inverse, of an i128 sequence.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented. Row `BINOMIAL-AND-MOBIUS-TRANSFORMS` writes this module and its test file `tests/transform.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! OEIS references (A-numbers only; no OEIS data is used): none (transforms of sequences; the OEIS names them in its transform list).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn binomial_transform(a: &[i128], out: &mut [i128]) -> Result<(), Error>
//! pub fn inverse_binomial_transform(a: &[i128], out: &mut [i128]) -> Result<(), Error>
//! pub fn mobius_transform(a: &[i128], out: &mut [i128]) -> Result<(), Error>
//! pub fn inverse_mobius_transform(a: &[i128], out: &mut [i128]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/transform.yaml` | `binomial_transform`, `inverse_binomial_transform`, `mobius_transform`, `inverse_mobius_transform` | `values.tsv` |
//!
//! Input rules and results:
//! Checks in this order: the binomial transforms refuse `a.len() > 128` (name `a`; then every
//! C(n, k) fits i128); every function refuses `out.len() < a.len()` (name `out`). The results
//! go to `out[..a.len()]`. Indexes: the binomial transforms take `a[0] = a_0`; the Moebius
//! transforms take `a[0] = a_1` (indexes from 1).
//! Overflow rule (the fixture follows it exactly): every term and every partial sum is a
//! checked i128 step in the order below; the first step that does not fit gives
//! `Error::Overflow`, also when the exact result would fit (the fixture holds such a row).
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! binomial_transform:         b_n = sum over k = 0..=n (ascending) of C(n, k) a_k;
//!                             term t = C(n, k) * a_k (checked), sum = sum + t (checked)
//! inverse_binomial_transform: the same, and t = -t (checked_neg) when n - k is odd
//!                             C(n, k): C(n, 0) = 1, C(n, k + 1) = C(n, k) (n - k) / (k + 1)
//!                             (exact in u128 through crate::arith::checked_mul_div, then
//!                             i128::try_from: every C(n, k) with n <= 127 fits i128)
//! mobius_transform:           b_n = sum over d | n, d ascending, of mu(n / d) a_d; skip
//!                             mu = 0; add a_d for mu = 1; for mu = -1 negate a_d
//!                             (checked_neg) and add it (checked)
//! inverse_mobius_transform:   b_n = sum over d | n, d ascending, of a_d (checked)
//! mu(m) for m <= a.len(): a private helper by trial division (no allocation).
//! ```

use crate::arith::checked_mul_div;
use crate::error::{Error, check_len, invalid, overflow};

/// A binomial input longer than this is refused: `C(n, k)` for `n <= 127` fits `i128`.
const BINOMIAL_MAX: usize = 128;

const TERM: &str = "a term or a partial sum does not fit i128";

/// `mu(m)` by trial division. `m >= 1`. Square factors give 0; otherwise `(-1)^k`.
const fn mu(m: u128) -> i8 {
    let mut rest = m;
    let mut factor = 2_u128;
    let mut sign = 1_i8;
    while factor <= rest {
        // `factor * factor > rest`, without a product that can leave `u128`.
        if factor > rest / factor {
            break;
        }
        if rest % factor == 0 {
            rest /= factor;
            if rest % factor == 0 {
                return 0;
            }
            sign = -sign;
        }
        match factor.checked_add(1) {
            Some(next) => factor = next,
            None => break,
        }
    }
    if rest > 1 { -sign } else { sign }
}

/// `C(n, k + 1) = C(n, k) * (n - k) / (k + 1)`, exact in `u128`.
fn next_binomial(coeff: u128, n: usize, k: usize) -> Result<u128, Error> {
    let numer = u128::try_from(n - k).map_err(|_| overflow(TERM))?;
    let denom = u128::try_from(k + 1).map_err(|_| overflow(TERM))?;
    checked_mul_div(coeff, numer, denom).ok_or(overflow(TERM))
}

/// `sum + C * value`, and `checked_neg` of the product when `negate` is set.
fn checked_add_term(sum: i128, coeff: u128, value: i128, negate: bool) -> Result<i128, Error> {
    let coeff_i = i128::try_from(coeff).map_err(|_| overflow(TERM))?;
    let mut term = coeff_i.checked_mul(value).ok_or(overflow(TERM))?;
    if negate {
        term = term.checked_neg().ok_or(overflow(TERM))?;
    }
    sum.checked_add(term).ok_or(overflow(TERM))
}

/// Add `value` for `sign == 1`, its negation for `sign == -1`, and nothing for `0`.
fn add_mu_term(sum: i128, value: i128, sign: i8) -> Result<i128, Error> {
    if sign == 0 {
        return Ok(sum);
    }
    let term = if sign < 0 {
        value.checked_neg().ok_or(overflow(TERM))?
    } else {
        value
    };
    sum.checked_add(term).ok_or(overflow(TERM))
}

fn write_binomial(a: &[i128], out: &mut [i128], negate_odd: bool) -> Result<(), Error> {
    if a.len() > BINOMIAL_MAX {
        return Err(invalid("a", "more than 128 terms"));
    }
    check_len("out", out.len(), a.len())?;
    for (n, slot) in out.iter_mut().enumerate().take(a.len()) {
        let mut sum = 0_i128;
        let mut coeff = 1_u128;
        for (k, value) in a.iter().copied().enumerate().take(n + 1) {
            let negate = negate_odd && (n - k) % 2 == 1;
            sum = checked_add_term(sum, coeff, value, negate)?;
            if k < n {
                coeff = next_binomial(coeff, n, k)?;
            }
        }
        *slot = sum;
    }
    Ok(())
}

fn write_over_divisors(
    a: &[i128],
    out: &mut [i128],
    mut fold: impl FnMut(i128, usize, i128) -> Result<i128, Error>,
) -> Result<(), Error> {
    check_len("out", out.len(), a.len())?;
    for (index, slot) in out.iter_mut().enumerate().take(a.len()) {
        let n = index + 1;
        let mut sum = 0_i128;
        for (offset, value) in a.iter().copied().enumerate().take(n) {
            let d = offset + 1;
            if n % d == 0 {
                sum = fold(sum, n / d, value)?;
            }
        }
        *slot = sum;
    }
    Ok(())
}

/// The binomial transform `b_n = sum_{k=0}^{n} C(n, k) a_k`, with `a[0] = a_0`.
///
/// The module doc names no OEIS A-number (the OEIS lists the transform, not one sequence).
///
/// # Usage
///
/// Use it to get the binomial sums of a sequence. To recover `a` from those sums, use
/// [`inverse_binomial_transform`]; for sums over divisors, use [`inverse_mobius_transform`].
/// `a` holds plain `i128` integers (no units), `a[0] = a_0`, at most 128 terms.
/// `out` is at least as long as `a`; only `out[..a.len()]` is written.
/// Common mistakes: a slice that starts at `a_1` (every index shifts), and the assumption
/// that 128 terms or fewer cannot overflow (large terms can).
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `a` when `a` has more than 128 terms (checked first).
/// - [`Error::InvalidInput`] with name `out` when `out` is shorter than `a`.
/// - [`Error::Overflow`] when a product `C(n, k) * a_k` or a partial sum does not fit `i128`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::binomial_transform;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0_i128; 4];
///     binomial_transform(&[1, 1, 1, 1], &mut out)?;
///     assert_eq!(out, [1, 2, 4, 8]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It applies the [binomial transform](https://en.wikipedia.org/wiki/Binomial_transform) with checked `i128` arithmetic. [`inverse_binomial_transform`] undoes it; the weights are [`binomial`](crate::binomial) values.
///
/// # See also
///
/// - [`inverse_binomial_transform`]: the inverse, with alternating signs.
/// - [`binomial()`](crate::binomial()): one coefficient `C(n, k)`, not a transform.
/// - [`euler_transform()`](crate::euler_transform()): another transform; it needs a work slice.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` are unspecified: they can hold partial values.
/// Read `out` only after `Ok`.
pub fn binomial_transform(a: &[i128], out: &mut [i128]) -> Result<(), Error> {
    write_binomial(a, out, false)
}

/// The inverse binomial transform `a_n = sum_{k=0}^{n} (-1)^{n-k} C(n, k) b_k`.
///
/// The module doc names no OEIS A-number (the OEIS lists the transform, not one sequence).
/// The product `C(n, k) * b_k` is checked before the sign change, so a step can overflow
/// when the exact result would fit.
///
/// # Usage
///
/// Use it to recover `a` from its binomial sums `b`. For the forward direction, use
/// [`binomial_transform`]; to invert divisor sums, use [`mobius_transform`].
/// The input slice (named `a`) holds the `b_n` as plain `i128` integers, `a[0] = b_0`,
/// at most 128 terms. `out` is at least as long; only `out[..a.len()]` is written.
/// Common mistakes: a slice that starts at index 1, and the assumption that a small final
/// result cannot overflow (each step is checked).
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `a` when `a` has more than 128 terms (checked first).
/// - [`Error::InvalidInput`] with name `out` when `out` is shorter than `a`.
/// - [`Error::Overflow`] when a product, its negation, or a partial sum does not fit `i128`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::inverse_binomial_transform;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0_i128; 4];
///     inverse_binomial_transform(&[1, 2, 4, 8], &mut out)?;
///     assert_eq!(out, [1, 1, 1, 1]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It reverses the [binomial transform](https://en.wikipedia.org/wiki/Binomial_transform) with alternating signs. Apply it to the output of [`binomial_transform`] to get the first slice back.
///
/// # See also
///
/// - [`binomial_transform`]: the forward transform, with no sign changes.
/// - [`mobius_transform`]: inverts sums over divisors, not binomial sums.
/// - [`binomial()`](crate::binomial()): one coefficient `C(n, k)`.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` are unspecified: they can hold partial values.
/// Read `out` only after `Ok`.
pub fn inverse_binomial_transform(a: &[i128], out: &mut [i128]) -> Result<(), Error> {
    write_binomial(a, out, true)
}

/// The Moebius transform `b_n = sum_{d|n} mu(n/d) a_d`, with `a[0] = a_1`.
///
/// The module doc names no OEIS A-number (the OEIS lists the transform, not one sequence).
///
/// # Usage
///
/// Use it to recover `a` from its divisor sums. To make the divisor sums, use
/// [`inverse_mobius_transform`]; to invert binomial sums, use [`inverse_binomial_transform`].
/// `a` holds plain `i128` integers (no units), `a[0] = a_1`: indexes start at 1.
/// `out` is at least as long as `a`; only `out[..a.len()]` is written.
/// Common mistakes: a slice that starts at `a_0`, and a mix-up of the two directions (this
/// function applies `mu`; the "inverse" one adds over divisors).
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `out` when `out` is shorter than `a`.
/// - [`Error::Overflow`] when a negated term or a partial sum does not fit `i128`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::mobius_transform;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0_i128; 6];
///     mobius_transform(&[1, 3, 4, 7, 6, 12], &mut out)?;
///     assert_eq!(out, [1, 2, 3, 4, 5, 6]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It applies the [Möbius inversion](https://en.wikipedia.org/wiki/M%C3%B6bius_inversion_formula) over the divisors of each place. [`inverse_mobius_transform`] undoes it; [`mobius`](crate::mobius) gives the weights.
///
/// # See also
///
/// - [`inverse_mobius_transform`]: the inverse, plain sums over divisors.
/// - [`inverse_binomial_transform`]: inverts binomial sums, not divisor sums.
/// - [`inverse_euler_transform()`](crate::inverse_euler_transform()): inverts the Euler transform.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` are unspecified: they can hold partial values.
/// Read `out` only after `Ok`.
pub fn mobius_transform(a: &[i128], out: &mut [i128]) -> Result<(), Error> {
    write_over_divisors(a, out, |sum, quot, value| {
        let quot = u128::try_from(quot).map_err(|_| overflow(TERM))?;
        add_mu_term(sum, value, mu(quot))
    })
}

/// The inverse Moebius transform `b_n = sum_{d|n} a_d`, with `a[0] = a_1`.
///
/// The module doc names no OEIS A-number (the OEIS lists the transform, not one sequence).
///
/// # Usage
///
/// Use it to sum a sequence over the divisors of each index. To undo these sums, use
/// [`mobius_transform`]; for binomial sums, use [`binomial_transform`].
/// `a` holds plain `i128` integers (no units), `a[0] = a_1`: indexes start at 1.
/// `out` is at least as long as `a`; only `out[..a.len()]` is written.
/// Common mistakes: a slice that starts at `a_0`, and the reading of "inverse" as the step
/// that applies `mu` (that is [`mobius_transform`]).
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `out` when `out` is shorter than `a`.
/// - [`Error::Overflow`] when a partial sum does not fit `i128`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::inverse_mobius_transform;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0_i128; 6];
///     inverse_mobius_transform(&[1, 1, 1, 1, 1, 1], &mut out)?;
///     assert_eq!(out, [1, 2, 2, 3, 2, 4]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It sums the terms at all divisors of each place, the opposite of the [Möbius transform](https://en.wikipedia.org/wiki/M%C3%B6bius_inversion_formula). Apply [`mobius_transform`] to the result to get the first slice back.
///
/// # See also
///
/// - [`mobius_transform`]: the inverse, with the Moebius function `mu`.
/// - [`binomial_transform`]: binomial sums over all earlier terms, not divisor sums.
/// - [`euler_transform()`](crate::euler_transform()): another transform; it needs a work slice.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` are unspecified: they can hold partial values.
/// Read `out` only after `Ok`.
pub fn inverse_mobius_transform(a: &[i128], out: &mut [i128]) -> Result<(), Error> {
    write_over_divisors(a, out, |sum, _quot, value| {
        sum.checked_add(value).ok_or(overflow(TERM))
    })
}

#[cfg(test)]
mod tests {
    use super::{add_mu_term, checked_add_term, mu, next_binomial};

    /// The square-root bound of the trial division must stop the loop for a large prime
    /// (about 31 600 steps, not about 10^9).
    #[test]
    fn mu_stops_at_the_square_root() {
        assert_eq!(mu(1_000_000_007), -1);
        assert_eq!(mu(1_000_000_007 * 2), 1);
        assert_eq!(mu(1_000_003 * 1_000_003), 0);
    }

    #[test]
    fn mu_inverts_the_constant_one() {
        assert_eq!(mu(1), 1);
        assert_eq!(mu(2), -1);
        assert_eq!(mu(4), 0);
        assert_eq!(mu(6), 1);
        assert_eq!(mu(30), -1);
        for n in 1..=64_u128 {
            let mut sum = 0_i8;
            let mut d = 1_u128;
            while d <= n {
                if n % d == 0 {
                    sum = sum.checked_add(mu(d)).unwrap();
                }
                d += 1;
            }
            let want = i8::from(n == 1);
            assert_eq!(sum, want);
        }
    }

    #[test]
    fn binomial_row_follows_the_recurrence() {
        let row10 = [1_u128, 10, 45, 120, 210, 252, 210, 120, 45, 10, 1];
        let mut coeff = 1_u128;
        for (k, want) in row10.iter().enumerate() {
            assert_eq!(coeff, *want);
            if k + 1 < row10.len() {
                coeff = next_binomial(coeff, 10, k).unwrap();
            }
        }
        coeff = 1;
        for k in 0..127 {
            assert!(i128::try_from(coeff).is_ok());
            coeff = next_binomial(coeff, 127, k).unwrap();
        }
        assert_eq!(coeff, 1);
    }

    #[test]
    fn term_multiplies_then_negates_then_adds() {
        assert_eq!(checked_add_term(4, 3, 5, true).unwrap(), -11);
        assert_eq!(checked_add_term(4, 3, 5, false).unwrap(), 19);
        let big = 1_i128 << 126;
        assert!(checked_add_term(0, 2, big, true).is_err());
        assert_eq!(checked_add_term(0, 1, big, true).unwrap(), -big);
    }

    #[test]
    fn mu_term_skips_zero_and_negates_minus_one() {
        assert_eq!(add_mu_term(5, 7, 0).unwrap(), 5);
        assert_eq!(add_mu_term(5, 7, 1).unwrap(), 12);
        assert_eq!(add_mu_term(5, 7, -1).unwrap(), -2);
        assert!(add_mu_term(0, i128::MIN, -1).is_err());
    }
}
