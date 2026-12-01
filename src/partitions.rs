//! The partition numbers p(n) and the numbers q(n) of partitions into distinct parts, as prefixes.
//!
//! Status: planned. Row `PARTITION-NUMBERS` writes this module and its test file `tests/partitions.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A000041 (partition numbers), A000009 (partitions into distinct parts).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn partitions_into<T: Uint>(out: &mut [T]) -> Result<(), Error>
//! pub fn distinct_partitions_into<T: Uint>(out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/partitions.yaml` | `partitions_into`, `distinct_partitions_into` | `values.tsv` |
//!
//! Input rules and results:
//! `out` gets the terms 0, 1, ..., `out.len() - 1`; an empty `out` is `Ok(())`. When a term
//! does not fit `T`: `Error::Overflow` (the content of `out` is then not specified).
//! p(n) fits u64 for n <= 416 and u128 for n <= 1458; q(n) fits u64 for n <= 791 and u128
//! for n <= 2821 (the fixture rows test these limits).
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! The coin-change products in place in `out`, in u128 through `T`, all terms positive, so
//! every intermediate value is at most the final term at its index (no spurious overflow):
//!
//! partitions_into:          out = [1, 0, 0, ...]; for k in 1..len: for i in k..len:
//!                           out[i] = out[i] + out[i - k]   (the product of 1 / (1 - x^k))
//! distinct_partitions_into: out = [1, 0, 0, ...]; for k in 1..len: for i in (k..len).rev():
//!                           out[i] = out[i] + out[i - k]   (the product of (1 + x^k))
//!
//! Work on `T` directly with `T::to_u128` / `crate::uint::fit` per addition (checked in
//! u128, then fit). Use iterators or `get`/`get_mut` (the lint `indexing_slicing` forbids
//! `out[i]` in src/). O(len^2) additions: about 2 million for len = 1459.
//! ```
