//! The Fibonacci numbers `F(n)` (OEIS A000045) and the Lucas numbers `L(n)` (OEIS A000032).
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
/// # Errors
///
/// [`Error::Overflow`] when `F(n)` does not fit `T` (`n > 93` for `u64`, `n > 186` for
/// `u128`).
///
/// # Examples
///
/// ```
/// use ricemath_sequences::fibonacci::fibonacci;
/// assert_eq!(fibonacci::<u64>(10), Ok(55));
/// assert_eq!(fibonacci::<u64>(93), Ok(12_200_160_415_121_876_738));
/// assert!(fibonacci::<u64>(94).is_err());
/// assert!(fibonacci::<u128>(94).is_ok());
/// ```
pub fn fibonacci<T: Uint>(n: u32) -> Result<T, Error> {
    fit(term(0, 1, n).ok_or(overflow(REASON))?, REASON)
}

/// The Lucas number `L(n)` (OEIS A000032): `L(0) = 2`, `L(1) = 1`.
///
/// # Errors
///
/// [`Error::Overflow`] when `L(n)` does not fit `T`.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::fibonacci::lucas;
/// assert_eq!(lucas::<u64>(0), Ok(2));
/// assert_eq!(lucas::<u128>(10), Ok(123));
/// ```
pub fn lucas<T: Uint>(n: u32) -> Result<T, Error> {
    fit(term(2, 1, n).ok_or(overflow(REASON))?, REASON)
}

/// Fills `out` with `F(0), F(1), ..., F(out.len() - 1)`.
///
/// # Errors
///
/// [`Error::Overflow`] when a term does not fit `T`; then the content of `out` is not
/// specified.
///
/// # Examples
///
/// ```
/// use ricemath_sequences::fibonacci::fibonacci_into;
/// let mut out = [0_u64; 8];
/// fibonacci_into(&mut out).unwrap();
/// assert_eq!(out, [0, 1, 1, 2, 3, 5, 8, 13]);
/// ```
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
/// # Examples
///
/// ```
/// use ricemath_sequences::fibonacci::fibonacci_index;
/// assert_eq!(fibonacci_index(0), Some(0));
/// assert_eq!(fibonacci_index(1), Some(1));
/// assert_eq!(fibonacci_index(144), Some(12));
/// assert_eq!(fibonacci_index(145), None);
/// ```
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
