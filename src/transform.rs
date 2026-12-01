//! The binomial transform and its inverse, and the Moebius transform and its inverse, of an i128 sequence.
//!
//! Status: planned. Row `BINOMIAL-AND-MOBIUS-TRANSFORMS` writes this module and its test file `tests/transform.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
