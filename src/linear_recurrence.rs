//! Terms of linear recurrences with constant coefficients: exact in i128, and mod m for a large index.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented. Row `LINEAR-RECURRENCE-TERMS` writes this module and its test file `tests/linear_recurrence.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! OEIS references (A-numbers only; no OEIS data is used): none.
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn linear_recurrence_nth(coeffs: &[i128], init: &[i128], n: u64, work: &mut [i128]) -> Result<i128, Error>
//! pub fn linear_recurrence_nth_mod(coeffs: &[u64], init: &[u64], n: u64, p: u64, work: &mut [u64]) -> Result<u64, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/linear_recurrence.yaml` | `linear_recurrence_nth`, `linear_recurrence_nth_mod` | `values.tsv` |
//!
//! Input rules and results:
//! The sequence: `a_i = init[i]` for `i < L = coeffs.len()`, `a_i = sum over j = 1..=L of
//! coeffs[j - 1] a_(i-j)` for `i >= L`. Checks of `linear_recurrence_nth` in this order:
//! `coeffs` empty (name `coeffs`), `init.len() != L` (name `init`), `work.len() < L` (name
//! `work`). Checks of `linear_recurrence_nth_mod` in this order: `p < 2` (name `p`); `coeffs`
//! empty or an element `>= p` (name `coeffs`); `init.len() != L` or an element `>= p` (name
//! `init`); `work.len() < 4 L` (name `work`). The modulus need not be prime.
//! Overflow rule of `linear_recurrence_nth`: for each i = L..=n, each product coeffs[j-1] *
//! a_(i-j) and each partial sum (j ascending) is a checked i128 step; the first that does not
//! fit is `Error::Overflow`, also when `a_n` itself would fit (the fixture holds such a row).
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! linear_recurrence_nth:     n < L: init[n]. Else step i = L..=n with a ring of the last L
//!                            terms in work (n steps; n = 10^6 is fast, n = 10^12 is not: use
//!                            the mod form or a closed form).
//! linear_recurrence_nth_mod: Fiduccia: a_n = sum r_i init[i] mod p where r(x) = x^n mod the
//!                            characteristic polynomial x^L - c_1 x^(L-1) - ... - c_L.
//!                            Square and multiply on polynomials of degree < L; a product has
//!                            degree < 2 L - 1; reduce it from the top: for d = 2L-2 down to
//!                            L, add t * c_j to the coefficient d - j (t = coefficient d).
//!                            work holds the result r, the base, and the product (4 L).
//!                            The base is x mod the polynomial: [0, 1, 0, ...] for L >= 2,
//!                            and [c_1] for L = 1 (x = c_1 mod x - c_1).
//!                            All products through crate::arith::mul_mod.
//! ```

use crate::arith::mul_mod;
use crate::error::{Error, check_len, invalid, overflow};

const STEP: &str = "a product or a partial sum does not fit i128";
const SHORT: &str = "buffer too short";

fn add_mod(a: u64, b: u64, p: u64) -> u64 {
    let reduced = (u128::from(a) + u128::from(b)) % u128::from(p);
    u64::try_from(reduced).unwrap_or(0)
}

fn take(work: &[u64], index: usize) -> Result<u64, Error> {
    work.get(index).copied().ok_or(invalid("work", SHORT))
}

fn put(work: &mut [u64], index: usize, value: u64) -> Result<(), Error> {
    *work.get_mut(index).ok_or(invalid("work", SHORT))? = value;
    Ok(())
}

fn checked_step(coeffs: &[i128], window: &[i128], start: usize) -> Result<i128, Error> {
    let order = coeffs.len();
    if order == 0 {
        return Err(invalid("coeffs", "empty"));
    }
    let mut total = 0_i128;
    for (j, coeff) in coeffs.iter().enumerate() {
        let back = j + 1;
        let index = start
            .checked_add(order - back)
            .ok_or(overflow(STEP))?
            .rem_euclid(order);
        let term = window.get(index).copied().ok_or(overflow(STEP))?;
        let product = coeff.checked_mul(term).ok_or(overflow(STEP))?;
        total = total.checked_add(product).ok_or(overflow(STEP))?;
    }
    Ok(total)
}

fn reduce_high(
    work: &mut [u64],
    coeffs: &[u64],
    p: u64,
    prod_at: usize,
    high: usize,
) -> Result<(), Error> {
    let order = coeffs.len();
    let mut degree = high;
    loop {
        let t = take(work, prod_at + degree)?;
        if t != 0 {
            for (j, coeff) in coeffs.iter().copied().enumerate() {
                let index = prod_at + degree - (j + 1);
                let current = take(work, index)?;
                put(work, index, add_mod(current, mul_mod(t, coeff, p), p))?;
            }
        }
        if degree == order {
            break;
        }
        degree -= 1;
    }
    Ok(())
}

fn mul_reduce_at(
    work: &mut [u64],
    coeffs: &[u64],
    p: u64,
    left_at: usize,
    right_at: usize,
    dest_at: usize,
) -> Result<(), Error> {
    let order = coeffs.len();
    let twice = order.checked_mul(2).ok_or(invalid("work", SHORT))?;
    let prod_at = twice;
    for offset in 0..twice {
        put(work, prod_at + offset, 0)?;
    }
    for i in 0..order {
        let x = take(work, left_at + i)?;
        for j in 0..order {
            let y = take(work, right_at + j)?;
            let index = prod_at + i + j;
            let current = take(work, index)?;
            put(work, index, add_mod(current, mul_mod(x, y, p), p))?;
        }
    }
    if order > 1 {
        reduce_high(work, coeffs, p, prod_at, twice - 2)?;
    }
    for offset in 0..order {
        let value = take(work, prod_at + offset)?;
        put(work, dest_at + offset, value)?;
    }
    Ok(())
}

fn prepare(work: &mut [u64], coeffs: &[u64]) -> Result<(), Error> {
    let order = coeffs.len();
    let twice = order.checked_mul(2).ok_or(invalid("work", SHORT))?;
    for index in 0..twice {
        put(work, index, 0)?;
    }
    put(work, 0, 1)?;
    if order == 1 {
        let coeff = coeffs.first().copied().ok_or(invalid("coeffs", "empty"))?;
        put(work, order, coeff)?;
    } else {
        put(work, order + 1, 1)?;
    }
    Ok(())
}

fn dot_mod(state: &[u64], init: &[u64], p: u64) -> u64 {
    let mut total = 0_u64;
    for (coeff, value) in state.iter().zip(init.iter()) {
        total = add_mod(total, mul_mod(*coeff, *value, p), p);
    }
    total
}

/// The term `a_n` of `a_i = sum_{j=1}^{L} coeffs[j - 1] * a_(i-j)`, exact in `i128`.
///
/// `a_i = init[i]` for `i < L` and `L = coeffs.len()`. No OEIS A-number: the module doc
/// names none.
///
/// # Usage
///
/// Use it for the exact (signed) term; use [`linear_recurrence_nth_mod`] for a large `n`.
/// `coeffs[0]` multiplies `a_(i-1)`; `init` is `a_0 .. a_(L-1)`, the same length `L >= 1`.
/// `n` is the index from 0; `work` is scratch of at least `L` values.
/// It takes `n` steps: `n = 10^6` is fast, `n = 10^12` is not.
/// Common mistakes: listing `coeffs` in reverse order; a `work` shorter than `L`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `coeffs` is empty (name `coeffs`), when `init.len() != L`
/// (name `init`), or when `work.len() < L` (name `work`), in that order.
///
/// [`Error::Overflow`] when a product or a partial sum (`j` ascending) does not fit
/// `i128`, also when `a_n` itself would fit.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::linear_recurrence_nth;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut work = [0_i128; 2];
///     assert_eq!(linear_recurrence_nth(&[1, 1], &[0, 1], 10, &mut work)?, 55);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It runs a [linear recurrence](https://en.wikipedia.org/wiki/Constant-recursive_sequence) step by step in checked `i128` arithmetic. For a huge index use [`linear_recurrence_nth_mod`]; to find the coefficients use [`guess_linear_recurrence`](crate::guess_linear_recurrence).
///
/// # See also
///
/// - [`linear_recurrence_nth_mod`]: the term mod `p`, in about `log n` polynomial steps.
/// - [`guess_linear_recurrence`](crate::guess_linear_recurrence): finds integer coefficients from terms.
/// - [`fibonacci`](crate::fibonacci()): the Fibonacci case, unsigned.
///
/// # Buffer state after an error
///
/// After an error the contents of `work` are unspecified: they can hold partial values.
/// `work` is scratch storage; its contents after `Ok` are not part of the result either.
pub fn linear_recurrence_nth(
    coeffs: &[i128],
    init: &[i128],
    n: u64,
    work: &mut [i128],
) -> Result<i128, Error> {
    if coeffs.is_empty() {
        return Err(invalid("coeffs", "empty"));
    }
    let order = coeffs.len();
    if init.len() != order {
        return Err(invalid("init", "length differs from the coefficients"));
    }
    check_len("work", work.len(), order)?;
    let order_u = u64::try_from(order).map_err(|_| overflow(STEP))?;
    if n < order_u {
        let index = usize::try_from(n).map_err(|_| overflow(STEP))?;
        return init.get(index).copied().ok_or(overflow(STEP));
    }
    for (slot, value) in work.iter_mut().zip(init.iter()) {
        *slot = *value;
    }
    let mut start = 0_usize;
    for _ in order_u..=n {
        let next = checked_step(coeffs, work, start)?;
        *work.get_mut(start).ok_or(overflow(STEP))? = next;
        start += 1;
        if start == order {
            start = 0;
        }
    }
    let newest = if start == 0 { order - 1 } else { start - 1 };
    work.get(newest).copied().ok_or(overflow(STEP))
}

/// The term `a_n mod p` by Fiduccia's method: `x^n` mod the characteristic polynomial.
///
/// `a_i = init[i]` for `i < L`, and `a_i = sum_{j=1}^{L} coeffs[j - 1] * a_(i-j) mod p`
/// after that. No OEIS A-number: the module doc names none. `p` need not be prime.
///
/// # Usage
///
/// Use it for a large index; use [`linear_recurrence_nth`] for the exact signed term.
/// `coeffs[0]` multiplies `a_(i-1)`; `init` is `a_0 .. a_(L-1)`, the same length `L >= 1`.
/// `n` is the index from 0; `p >= 2` is the modulus; every element is in `0..p`.
/// `work` is scratch of at least `4 L` values.
/// Common mistakes: a `work` of only `L` values; a negative coefficient `-c` must be
/// given as its residue (`p - c` for `0 < c < p`).
///
/// # Errors
///
/// [`Error::InvalidInput`] when `p < 2` (name `p`), when `coeffs` is empty or an element
/// is `>= p` (name `coeffs`), when `init.len() != L` or an element is `>= p` (name
/// `init`), or when `work.len() < 4 L` (name `work`), in that order.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::linear_recurrence_nth_mod;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut work = [0_u64; 8];
///     let term = linear_recurrence_nth_mod(&[1, 1], &[0, 1], 10, 1_000_000_007, &mut work)?;
///     assert_eq!(term, 55);
///     let mut one = [0_u64; 4];
///     assert_eq!(linear_recurrence_nth_mod(&[2], &[1], 10, 1000, &mut one)?, 24);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It uses Fiduccia's method with [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring) on polynomials. [`linear_recurrence_nth`] gives the exact term for a small index; [`berlekamp_massey`](fn@crate::berlekamp_massey) can find the coefficients.
///
/// # See also
///
/// - [`linear_recurrence_nth`]: the exact term in `i128`, by single steps.
/// - [`berlekamp_massey`](crate::berlekamp_massey()): finds a recurrence over a prime field.
/// - [`guess_linear_recurrence`](crate::guess_linear_recurrence): finds an integer recurrence.
///
/// # Buffer state after an error
///
/// After an error the contents of `work` are unspecified: they can hold partial values.
/// `work` is scratch storage; its contents after `Ok` are not part of the result either.
pub fn linear_recurrence_nth_mod(
    coeffs: &[u64],
    init: &[u64],
    n: u64,
    p: u64,
    work: &mut [u64],
) -> Result<u64, Error> {
    if p < 2 {
        return Err(invalid("p", "below 2"));
    }
    if coeffs.is_empty() || coeffs.iter().any(|&coeff| coeff >= p) {
        return Err(invalid("coeffs", "empty or not below the modulus"));
    }
    let order = coeffs.len();
    if init.len() != order || init.iter().any(|&value| value >= p) {
        return Err(invalid(
            "init",
            "length differs from the coefficients or not below the modulus",
        ));
    }
    let need = order.checked_mul(4).ok_or(invalid("work", SHORT))?;
    check_len("work", work.len(), need)?;
    prepare(work, coeffs)?;
    let mut exponent = n;
    while exponent > 0 {
        if exponent & 1 == 1 {
            mul_reduce_at(work, coeffs, p, 0, order, 0)?;
        }
        mul_reduce_at(work, coeffs, p, order, order, order)?;
        exponent >>= 1;
    }
    Ok(dot_mod(work, init, p))
}

#[cfg(test)]
mod tests {
    use super::{STEP, add_mod, checked_step, mul_reduce_at, overflow};

    #[test]
    fn checked_step_sums_in_ascending_j_and_stops() {
        assert_eq!(checked_step(&[1, 1], &[0, 1], 0), Ok(1));
        assert_eq!(checked_step(&[1, 1], &[3, 5], 1), Ok(8));
        // The first partial sum is i128::MAX + 1. The wide total would fit.
        let coeffs = [i128::MAX, 1, -1];
        assert_eq!(checked_step(&coeffs, &[1, 1, 1], 0), Err(overflow(STEP)));
        // 2 * (2^126 + 1) does not fit, although 2 a_1 - a_0 would.
        let newest = (1_i128 << 126) + 1;
        let window = [1_i128 << 126, newest];
        assert_eq!(checked_step(&[2, -1], &window, 0), Err(overflow(STEP)));
    }

    #[test]
    fn add_mod_reduces_a_sum_past_the_modulus() {
        assert_eq!(add_mod(5, 6, 7), 4);
        let p = u64::MAX;
        assert_eq!(add_mod(p - 1, p - 1, p), p - 2);
        assert_eq!(add_mod(p - 1, 1, p), 0);
    }

    #[test]
    fn mul_reduce_reduces_from_the_high_degree() {
        let mut work = [0_u64; 8];
        work[2] = 0;
        work[3] = 1;
        mul_reduce_at(&mut work, &[1, 1], 1000, 2, 2, 2).unwrap();
        assert_eq!([work[2], work[3]], [1, 1]);
        mul_reduce_at(&mut work, &[1, 1], 1000, 2, 2, 2).unwrap();
        assert_eq!([work[2], work[3]], [2, 3]);
        mul_reduce_at(&mut work, &[1, 1], 2, 2, 2, 2).unwrap();
        assert_eq!([work[2], work[3]], [1, 1]);
        let mut one = [0_u64; 4];
        one[1] = 5;
        mul_reduce_at(&mut one, &[5], 7, 1, 1, 1).unwrap();
        assert_eq!(one[1], 4);
    }
}
