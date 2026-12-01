//! The Euler transform of an i128 sequence and its inverse.
//!
//! Status: planned. Row `EULER-TRANSFORM` writes this module and its test file `tests/euler_transform.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
