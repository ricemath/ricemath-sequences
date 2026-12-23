//! The Fibonacci numbers `F(n)` (OEIS A000045) and the Lucas numbers `L(n)` (OEIS A000032).
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented in the seed. This module is the model of every function row: the
//! input rules, the overflow rule, the docs and the tests (`tests/fibonacci.rs`).
//!
//! `F(0) = 0`, `F(1) = 1`, `F(n) = F(n - 1) + F(n - 2)`; `L(0) = 2`, `L(1) = 1`, same
//! recurrence. Method: the recurrence with checked addition in `u128`, stopped at the first
//! overflow. Every term before `F(n)` is at most `F(n)`, so an overflow of a term is an
//! overflow of the result: the method has no spurious overflow. `F(186)` is the largest
//! Fibonacci number in `u128` and `F(93)` the largest in `u64`, so a call does at most 187
//! additions.

use crate::error::{Error, overflow};
use crate::uint::{Uint, fit};

const REASON: &str = "the term does not fit the output type";

/// The term `n` of the sequence with the start values `a0`, `a1` and the Fibonacci rule.
fn term(a0: u128, a1: u128, n: u32) -> Option<u128> {
    if n == 0 {
        return Some(a0);
    }
    let (mut a, mut b) = (a0, a1);
    for _ in 1..n {
        let c = a.checked_add(b)?;
        a = b;
        b = c;
    }
    Some(b)
}

/// The Fibonacci number `F(n)` (OEIS A000045).
///
/// # Usage
///
/// Use it for one term; use [`fibonacci_into`] when you need all terms up to an index.
/// `n` is the index (a `u32`), counted from `F(0) = 0`.
/// The output type `T` is `u64` (`n <= 93`) or `u128` (`n <= 186`).
/// Common mistakes: counting from 1 (`F(1) = F(2) = 1`); choosing `u64` for `n > 93`.
///
/// # Errors
///
/// [`Error::Overflow`] when `F(n)` does not fit `T` (`n > 93` for `u64`, `n > 186` for
/// `u128`).
///
/// # Examples
///
/// ```
/// use ricemath_sequences::fibonacci;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     assert_eq!(fibonacci::<u64>(10)?, 55);
///     assert_eq!(fibonacci::<u64>(93)?, 12_200_160_415_121_876_738);
///     assert!(fibonacci::<u64>(94).is_err());
///     assert!(fibonacci::<u128>(94).is_ok());
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It computes a term of the [Fibonacci sequence](https://en.wikipedia.org/wiki/Fibonacci_sequence) by repeated checked addition. Call [`fibonacci_into`] for many terms, [`fibonacci_index`] for the reverse question, and [`lucas`] for the same rule with other start values.
///
/// # See also
///
/// - [`fibonacci_into`]: fills a slice with the first terms.
/// - [`fibonacci_index`]: the inverse, from a value to its index.
/// - [`lucas`]: the same recurrence with start values 2 and 1.
/// - [`linear_recurrence_nth_mod`](crate::linear_recurrence_nth_mod): a term mod `p` at a large index.
pub fn fibonacci<T: Uint>(n: u32) -> Result<T, Error> {
    fit(term(0, 1, n).ok_or(overflow(REASON))?, REASON)
}

/// The Lucas number `L(n)` (OEIS A000032): `L(0) = 2`, `L(1) = 1`.
///
/// # Usage
///
/// Use it for one Lucas number; use [`fibonacci`] for the sequence that starts 0, 1.
/// `n` is the index (a `u32`), counted from `L(0) = 2`; `T` is `u64` or `u128`.
/// `L(n) >= F(n)`, so it leaves `T` no later than [`fibonacci`] does.
/// Common mistakes: expecting `L(0) = 0` or 1; reusing the Fibonacci index limits.
///
/// # Errors
///
/// [`Error::Overflow`] when `L(n)` does not fit `T`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::lucas;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     assert_eq!(lucas::<u64>(0)?, 2);
///     assert_eq!(lucas::<u128>(10)?, 123);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It computes a term of the [Lucas sequence](https://en.wikipedia.org/wiki/Lucas_sequence) by repeated checked addition. Compare [`fibonacci`], which has start values 0 and 1.
///
/// # See also
///
/// - [`fibonacci`]: the same recurrence with start values 0 and 1.
/// - [`linear_recurrence_nth`](crate::linear_recurrence_nth): any start values and coefficients, in `i128`.
pub fn lucas<T: Uint>(n: u32) -> Result<T, Error> {
    fit(term(2, 1, n).ok_or(overflow(REASON))?, REASON)
}

/// Fills `out` with `F(0), F(1), ..., F(out.len() - 1)`.
///
/// # Usage
///
/// Use it for a whole prefix; use [`fibonacci`] for a single term.
/// `out.len()` is the number of terms, not the last index; an empty slice succeeds.
/// `u64` holds up to 94 terms (`F(93)`), `u128` up to 187 terms (`F(186)`).
/// Common mistakes: passing a slice of length `n` and expecting `F(n)` in it (it needs
/// length `n + 1`); reading `out` after an error.
///
/// # Errors
///
/// [`Error::Overflow`] when a term does not fit `T`; then the content of `out` is not
/// specified.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::fibonacci_into;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0_u64; 8];
///     fibonacci_into(&mut out)?;
///     assert_eq!(out, [0, 1, 1, 2, 3, 5, 8, 13]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It uses the [Fibonacci rule](https://en.wikipedia.org/wiki/Fibonacci_sequence) along your slice. Call [`fibonacci`] for one term and [`fibonacci_index`] to find the place of a value.
///
/// # See also
///
/// - [`fibonacci`]: one term by index.
/// - [`fibonacci_index`]: finds the index of a value.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` are unspecified: they can hold partial values.
/// Read `out` only after `Ok`.
pub fn fibonacci_into<T: Uint>(out: &mut [T]) -> Result<(), Error> {
    // a = F(i) and b = F(i + 1), each None once it does not fit u128
    let (mut a, mut b) = (Some(0_u128), Some(1_u128));
    for slot in out.iter_mut() {
        *slot = fit(a.ok_or(overflow(REASON))?, REASON)?;
        let c = match (a, b) {
            (Some(x), Some(y)) => x.checked_add(y),
            _ => None,
        };
        a = b;
        b = c;
    }
    Ok(())
}

/// Membership: the index `n` with `F(n) = x`, or `None` when `x` is not a Fibonacci number.
/// For `x = 1` the index is 1 (`F(1) = F(2) = 1`).
///
/// # Usage
///
/// Use it to test whether a value is a Fibonacci number; use [`fibonacci`] for the
/// opposite direction. `x` is any `u128` value; cast a `u64` with `u128::from`.
/// Common mistakes: passing an index instead of a value; expecting index 2 for `x = 1`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::fibonacci_index;
/// assert_eq!(fibonacci_index(0), Some(0));
/// assert_eq!(fibonacci_index(1), Some(1));
/// assert_eq!(fibonacci_index(144), Some(12));
/// assert_eq!(fibonacci_index(145), None);
/// ```
///
/// # How it fits
///
/// It walks up the [Fibonacci numbers](https://en.wikipedia.org/wiki/Fibonacci_sequence) until it reaches or passes `x`. It is the reverse of [`fibonacci`]; [`fibonacci_into`] gives the whole list.
///
/// # See also
///
/// - [`fibonacci`]: the inverse, from an index to its term.
/// - [`fibonacci_into`]: lists the terms themselves.
/// - [`polygonal_index`](crate::polygonal_index): membership for the polygonal numbers.
#[must_use]
pub fn fibonacci_index(x: u128) -> Option<u32> {
    let (mut a, mut b, mut n) = (0_u128, 1_u128, 0_u32);
    loop {
        if a == x {
            return Some(n);
        }
        if a > x {
            return None;
        }
        let c = a.checked_add(b);
        a = b;
        n += 1;
        match c {
            Some(c) => b = c,
            // a = F(186) is the last term in u128: compare it, then stop
            None => return (a == x).then_some(n),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn term_stops_at_the_first_overflow() {
        assert_eq!(term(0, 1, 186).map(|v| v > 0), Some(true));
        assert_eq!(term(0, 1, 187), None);
        assert_eq!(term(0, 1, u32::MAX), None);
        assert_eq!(term(2, 1, 1), Some(1));
    }
}
