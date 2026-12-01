//! Terms of linear recurrences with constant coefficients: exact in i128, and mod m for a large index.
//!
//! Status: planned. Row `LINEAR-RECURRENCE-TERMS` writes this module and its test file `tests/linear_recurrence.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
