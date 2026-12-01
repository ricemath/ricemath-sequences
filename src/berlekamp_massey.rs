//! The Berlekamp-Massey algorithm over the prime field GF(p): the shortest linear recurrence of a finite sequence.
//!
//! Status: planned. Row `BERLEKAMP-MASSEY` writes this module and its test file `tests/berlekamp_massey.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
