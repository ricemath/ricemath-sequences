//! The Berlekamp-Massey algorithm over the prime field GF(p): the shortest linear recurrence of a finite sequence.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented. Row `BERLEKAMP-MASSEY` writes this module and its test file `tests/berlekamp_massey.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! OEIS references (A-numbers only; no OEIS data is used): none.
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn berlekamp_massey(seq: &[u64], p: u64, out: &mut [u64], work: &mut [u64]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/berlekamp_massey.yaml` | `berlekamp_massey` | `values.tsv` |
//!
//! Input rules and results:
//! Checks in this order: `p` prime (`crate::arith::is_prime`; else name `p`); each element
//! of `seq` below `p` (name `seq`); `out.len() >= seq.len()` (name `out`);
//! `work.len() >= 2 * seq.len() + 2` (name `work`). Returns `L`, the length of the shortest
//! recurrence, and `out[..L] = c_1, ..., c_L` with `a_i = sum c_j a_(i-j) mod p` for
//! `i = L..seq.len()`. All zeros (or an empty `seq`) give `L = 0`. The coefficients are unique
//! when `2 L <= seq.len()`; the fixture rows have only such sequences.
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! Massey's algorithm with the connection polynomial C(x) = 1 + C_1 x + ... (in out) and the
//! previous polynomial B(x) (in work; the other half of work holds the copy T):
//! C = 1, B = 1, L = 0, m = 1, b = 1; for n in 0..len:
//!   d = s_n + sum over i = 1..=L of C_i s_(n-i)  (mod p, with crate::arith::mul_mod)
//!   d = 0: m = m + 1
//!   else: coef = d * b^(p-2) mod p (crate::arith::pow_mod); T = C;
//!         C_(i+m) = C_(i+m) - coef * B_i for each i
//!         if 2 L <= n: L = n + 1 - L, B = T, b = d, m = 1  else: m = m + 1
//! Finally c_j = (p - C_j) mod p (the recurrence coefficients are the negated C_j).
//! ```

use crate::Error;
use crate::arith::{is_prime, mul_mod, pow_mod};
use crate::error::{check_len, invalid};

/// Finds the shortest recurrence `a_n = sum c_j a_(n-j)` over GF(`p`).
///
/// Returns its length `L` and writes the coefficients to the first `L` entries of
/// `out`. Empty and zero sequences have length zero. There is no OEIS reference.
/// The connection polynomial has implicit constant term one in `out`; `work`
/// holds the previous polynomial and a copy, each including its constant term.
///
/// # Usage
///
/// Infer a recurrence from residues `0 <= seq[i] < p`, for a prime
/// `2 <= p <= u64::MAX`. Use [`guess_linear_recurrence`](crate::guess_linear_recurrence)
/// for integer coefficients instead. For `N = seq.len()` terms, provide at
/// least `N` output entries and `2 * N + 2` scratch entries, even for an
/// empty sequence. Only the first `L` output entries are coefficients;
/// they are unique when `2 * L <= N`. Empty or all-zero input gives `L = 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if `p` is not prime, a sequence element is
/// at least `p`, `out` has fewer than `seq.len()` entries, or `work` has fewer
/// than `2 * seq.len() + 2` entries (or that length cannot fit `usize`),
/// checked in that order.
///
/// # Examples
/// ```
/// use ricemath_sequences::berlekamp_massey;
/// let mut out = [0; 6];
/// let mut work = [0; 14];
/// let l = berlekamp_massey(
///     &[0, 1, 1, 2, 3, 5], 101, &mut out, &mut work,
/// ).unwrap();
/// assert_eq!(l, 2);
/// assert_eq!(&out[..l], &[1, 1]);
/// ```
///
/// # How it fits
///
/// It runs the [Berlekamp-Massey algorithm](https://en.wikipedia.org/wiki/Berlekamp%E2%80%93Massey_algorithm) over a [finite field](https://en.wikipedia.org/wiki/Finite_field) of prime size. [`guess_linear_recurrence`](crate::guess_linear_recurrence) builds on it, and [`linear_recurrence_nth_mod`](crate::linear_recurrence_nth_mod) can then give far-away terms.
///
/// # See also
///
/// [`guess_linear_recurrence`](crate::guess_linear_recurrence) seeks integer coefficients.
/// [`linear_recurrence_nth_mod`](crate::linear_recurrence_nth_mod) evaluates a known recurrence for a modulus of at least two.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` and `work` are unspecified: they can hold partial
/// values. Read `out` only after `Ok`.
pub fn berlekamp_massey(
    seq: &[u64],
    p: u64,
    out: &mut [u64],
    work: &mut [u64],
) -> Result<usize, Error> {
    if !is_prime(p) {
        return Err(invalid("p", "must be prime"));
    }
    if seq.iter().any(|&v| v >= p) {
        return Err(invalid("seq", "elements must be below p"));
    }
    let size = seq.len();
    check_len("out", out.len(), size)?;
    let need = size
        .checked_add(1)
        .and_then(|n| n.checked_mul(2))
        .ok_or_else(|| invalid("work", "required length is too large"))?;
    check_len("work", work.len(), need)?;
    let (previous, copy) = work.split_at_mut(size + 1);
    previous.fill(0);
    if let Some(first) = previous.first_mut() {
        *first = 1;
    }
    out.fill(0);
    let (mut length, mut shift, mut last) = (0, 1, 1);
    for (n, &value) in seq.iter().enumerate() {
        let mut discrepancy = value;
        for (j, &coefficient) in out.iter().take(length).enumerate() {
            if let Some(&term) = seq.get(n - j - 1) {
                discrepancy = sub_mod(discrepancy, sub_mod(0, mul_mod(coefficient, term, p), p), p);
            }
        }
        if discrepancy == 0 {
            shift += 1;
            continue;
        }
        let factor = mul_mod(discrepancy, pow_mod(last, p - 2, p), p);
        if let Some(first) = copy.first_mut() {
            *first = 1;
        }
        for (saved, &coefficient) in copy.iter_mut().skip(1).zip(out.iter().take(size)) {
            *saved = coefficient;
        }
        for (j, coefficient) in out.iter_mut().take(size).enumerate() {
            if let Some(i) = (j + 1).checked_sub(shift) {
                if let Some(&old) = previous.get(i) {
                    *coefficient = sub_mod(*coefficient, mul_mod(factor, old, p), p);
                }
            }
        }
        if length <= n / 2 {
            length = n + 1 - length;
            for (old, &saved) in previous.iter_mut().zip(copy.iter()) {
                *old = saved;
            }
            last = discrepancy;
            shift = 1;
        } else {
            shift += 1;
        }
    }
    for coefficient in out.iter_mut().take(length) {
        *coefficient = sub_mod(0, *coefficient, p);
    }
    Ok(length)
}

// Both operands are residues; this form avoids overflowing even for large primes.
const fn sub_mod(a: u64, b: u64, p: u64) -> u64 {
    if a >= b { a - b } else { p - (b - a) }
}

#[cfg(test)]
mod tests {
    use super::sub_mod;

    #[test]
    fn subtraction_at_boundaries() {
        assert_eq!(sub_mod(0, 0, 2), 0);
        assert_eq!(sub_mod(0, 1, 2), 1);
        assert_eq!(sub_mod(u64::MAX - 2, u64::MAX - 3, u64::MAX), 1);
        assert_eq!(sub_mod(1, u64::MAX - 1, u64::MAX), 2);
    }
}
