//! Factorials, double factorials, derangements and the figurate (polygonal and pyramidal) numbers, with membership of the polygonal numbers.
//!
//! Status: planned. Row `FACTORIALS-AND-FIGURATE-NUMBERS` writes this module and its test file `tests/elementary.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A000142 (factorials), A006882 (double factorials), A000166 (derangements); the polygonal numbers are a family (no one A-number).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn factorial<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn double_factorial<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn subfactorial<T: Uint>(n: u32) -> Result<T, Error>
//! pub fn polygonal<T: Uint>(s: u32, n: u64) -> Result<T, Error>
//! pub fn pyramidal<T: Uint>(s: u32, n: u64) -> Result<T, Error>
//! pub fn polygonal_index(s: u32, x: u64) -> Result<Option<u64>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/elementary.yaml` | `factorial`, `double_factorial`, `subfactorial`, `polygonal`, `pyramidal`, `polygonal_index` | `values.tsv` |
//!
//! Input rules and results:
//! `polygonal`, `pyramidal` and `polygonal_index` refuse `s < 3`:
//! `crate::error::invalid("s", ...)`. A result above `T` is `Error::Overflow`.
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! All in u128 with checked operations; every intermediate value is at most the result.
//!
//! factorial(n):        product 2 * 3 * ... * n, stop at the first overflow (0! = 1)
//! double_factorial(n): n (n - 2) (n - 4) ... down to 1 or 2 (0!! = 1); multiply from the
//!                      small end (2 or 1 upward) so that each partial product is at most
//!                      the result
//! subfactorial(n):     !0 = 1, !n = n * !(n - 1) + (-1)^n, n = 1, 2, ...: for an odd n
//!                      compute n * !(n - 1) - 1 as (n * !(n - 1)) checked, then - 1 (the
//!                      product is !n + 1; it overflows only when !n = u128::MAX, which no n
//!                      gives)
//! polygonal(s, n):     P(s, n) = n + (s - 2) * T where T = n (n - 1) / 2 (halve the even
//!                      factor first); s = 3 gives the triangular numbers, s = 4 the squares
//! pyramidal(s, n):     sum of P(s, i), i = 0..=n = C(n + 1, 2) + (s - 2) C(n + 1, 3);
//!                      C(n + 1, 3) = (n + 1) n (n - 1) / 6: divide by 2 and by 3 out of the
//!                      factors that hold them before the products
//! polygonal_index(s, x): x = 0: Some(0). Else d = (s - 4)^2 + 8 (s - 2) x in u128 (exact:
//!                      s < 2^32, x < 2^64), r = crate::arith::isqrt(d); Some(n) with
//!                      n = (r + s - 4) / (2 (s - 2)) when r * r = d and the division is
//!                      exact, else None. For s = 3 the term s - 4 is -1: use signed i128.
//! ```
