//! Binomial coefficients, Catalan numbers, Bell numbers and the Stirling numbers of both kinds.
//!
//! Status: planned. Row `COMBINATORIAL-NUMBERS` writes this module and its test file `tests/combinatorial.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A007318 (Pascal's triangle), A000108 (Catalan), A000110 (Bell), A008277 (Stirling numbers of the second kind), A008275 (Stirling numbers of the first kind, signed; this crate gives the absolute values).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn binomial<T: Uint>(n: u64, k: u64) -> Result<T, Error>
//! pub fn catalan<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn bell<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn stirling2<T: Uint>(n: u32, k: u32) -> Result<T, Error>
//! pub fn stirling1<T: Uint>(n: u32, k: u32) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/combinatorial.yaml` | `binomial`, `catalan`, `bell`, `stirling2`, `stirling1` | `values.tsv` |
//!
//! Input rules and results:
//! `binomial(n, k)` is 0 for `k > n`. `stirling2` and `stirling1` refuse `n > 65_535`:
//! `crate::error::invalid("n", ...)`. No other input is refused; a result above `T` is
//! `Error::Overflow` (convert with `crate::uint::fit`).
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! Every method below works in `u128` with checked operations, and every intermediate value
//! is at most the result, so an overflow of a step is an overflow of the result (no spurious
//! overflow); then `fit::<T>`.
//!
//! binomial(n, k):  k > n: 0.  k = min(k, n - k);  r = 1;
//!                  for i in 1..=k: r = crate::arith::checked_mul_div(r, n - k + i, i)
//!                  (r is C(n - k + i, i) after step i: exact, and at most the result)
//! catalan(n):      c = 1; for m in 1..=n: c = checked_mul_div(c, 4 m - 2, m + 1)
//!                  (C(m) = C(m - 1) (4 m - 2) / (m + 1)); n > 1000: Overflow at once
//! bell(n):         the Bell triangle: row 0 = [1]; row m + 1 starts with the last entry of
//!                  row m, then each entry is the one before plus the entry above it.
//!                  Bell(0) = 1; for n >= 1 Bell(n) = the LAST entry of row n - 1: build
//!                  rows 0..=n - 1 only (their entries are at most Bell(n); row n would
//!                  reach Bell(n + 1) and overflow too early). Bell(n) does not fit u128
//!                  for n >= 64 (Overflow at once); keep the row in a stack array
//!                  [u128; 64]; stop at the first overflow.
//! stirling2(n, k): k > n: 0.  k = 0: [n = 0].  k = 1: 1.  k >= 2 and n - k >= 128:
//!                  Overflow (S2(n, k) >= S2(n - k + 2, 2) = 2^(n-k+1) - 1 > u128::MAX).
//!                  Else the band w[d] = S2(j + d, j), d = 0..=n - k, in [u128; 128]:
//!                  start w = [1, 0, 0, ...] (j = 0); for j in 1..=k, for d in 0..=n - k:
//!                  w[d] = w[d] + j * w[d - 1] (w[d - 1] already new; d = 0: w[0] = 1);
//!                  result w[n - k].
//! stirling1(n, k): unsigned, c(n, k) = |s(n, k)|. k > n: 0.  k = 0: [n = 0].
//!                  n - k >= 35: Overflow (c(n, k) >= (n - k)! > u128::MAX).
//!                  Same band, w[d] = c(j + d, j): w[d] = w[d] + (j + d - 1) * w[d - 1].
//! ```
