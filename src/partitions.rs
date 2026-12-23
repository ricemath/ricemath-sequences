//! The partition numbers p(n) and the numbers q(n) of partitions into distinct parts, as prefixes.
//!
//! Floating-point accuracy (D45): not applicable; exact integer arithmetic.
//!
//! Status: implemented. Row `PARTITION-NUMBERS` writes this module and its test file `tests/partitions.rs`,
//! and sets `status: implemented` in the spec file named below.
//! The functions below fill caller-owned buffers without allocation.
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

use crate::error::overflow;
use crate::uint::fit;
use crate::{Error, Uint};

/// Fills `out` with p(n), the number of partitions of n (OEIS A000041).
///
/// The empty partition contributes p(0) = 1. An empty buffer succeeds.
///
/// # Usage
/// Use it for all partitions of each n; use [`distinct_partitions_into`] when no part may
/// repeat. `out[n]` gets `p(n)`, so `out.len()` is the number of terms (largest n plus 1).
/// `p(n)` fits `u64` for `n <= 416` and `u128` for `n <= 1458`.
/// The cost is `O(len^2)` additions.
/// Common mistakes: a buffer of length n to get `p(n)` (it needs `n + 1`).
///
/// # Errors
/// Returns [`Error::Overflow`] when a term does not fit `T`.
/// The buffer contents on error are unspecified.
///
/// # Examples
/// ```
/// use ricemath_sequences::partitions_into;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0_u64; 6];
///     partitions_into(&mut out)?;
///     assert_eq!(out, [1, 1, 2, 3, 5, 7]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It counts the [partitions](https://en.wikipedia.org/wiki/Partition_(number_theory)) of each number with an in-place table of exact sums. For distinct parts use [`distinct_partitions_into`]; [`euler_transform`](fn@crate::euler_transform) of a list of ones gives the same numbers.
///
/// # See also
/// - [`distinct_partitions_into`]: counts only partitions into distinct parts.
/// - [`euler_transform`](crate::euler_transform()): gives `p(1), p(2), ...` from all ones.
/// - [`bell`](crate::bell): counts partitions of a set, not of an integer.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` are unspecified: they can hold partial values.
/// Read `out` only after `Ok`.
pub fn partitions_into<T: Uint>(out: &mut [T]) -> Result<(), Error> {
    initialize(out)?;
    for k in 1..out.len() {
        for i in k..out.len() {
            add_term(out, i, k)?;
        }
    }
    Ok(())
}

/// Fills `out` with q(n), partitions of n into distinct parts (OEIS A000009).
///
/// The empty partition contributes q(0) = 1. An empty buffer succeeds.
///
/// # Usage
/// Use it when no part may repeat; use [`partitions_into`] when parts may repeat.
/// `out[n]` gets `q(n)`, so `out.len()` is the number of terms (largest n plus 1).
/// `q(n)` fits `u64` for `n <= 791` and `u128` for `n <= 2821`.
/// The cost is `O(len^2)` additions.
/// Common mistakes: a buffer of length n to get `q(n)` (it needs `n + 1`).
///
/// # Errors
/// Returns [`Error::Overflow`] when a term does not fit `T`.
/// The buffer contents on error are unspecified.
///
/// # Examples
/// ```
/// use ricemath_sequences::distinct_partitions_into;
///
/// fn main() -> Result<(), ricemath_sequences::Error> {
///     let mut out = [0_u128; 6];
///     distinct_partitions_into(&mut out)?;
///     assert_eq!(out, [1, 1, 1, 2, 2, 3]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// It counts the [partitions into distinct parts](https://en.wikipedia.org/wiki/Partition_(number_theory)) with an in-place table of exact sums. The companion [`partitions_into`] allows repeated parts.
///
/// # See also
/// - [`partitions_into`]: counts all partitions, with repeated parts.
/// - [`euler_transform`](crate::euler_transform()): counts from a sequence of exponents.
///
/// # Buffer state after an error
///
/// After an error the contents of `out` are unspecified: they can hold partial values.
/// Read `out` only after `Ok`.
pub fn distinct_partitions_into<T: Uint>(out: &mut [T]) -> Result<(), Error> {
    initialize(out)?;
    for k in 1..out.len() {
        for i in (k..out.len()).rev() {
            add_term(out, i, k)?;
        }
    }
    Ok(())
}

fn initialize<T: Uint>(out: &mut [T]) -> Result<(), Error> {
    out.fill(T::default());
    if let Some(first) = out.first_mut() {
        *first = fit(1, "partition seed")?;
    }
    Ok(())
}

// Callers supply k <= i < out.len(). Read before borrowing the destination.
fn add_term<T: Uint>(out: &mut [T], i: usize, k: usize) -> Result<(), Error> {
    if let Some(previous) = out.get(i - k).copied() {
        if let Some(current) = out.get_mut(i) {
            let sum = current
                .to_u128()
                .checked_add(previous.to_u128())
                .ok_or(overflow("partition sum"))?;
            *current = fit(sum, "partition term")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialization_replaces_contents() {
        let mut out = [9_u64; 3];
        initialize(&mut out).unwrap();
        assert_eq!(out, [1, 0, 0]);
        initialize::<u128>(&mut []).unwrap();
    }

    #[test]
    fn addition_checks_both_widths() {
        let mut small = [1_u64, u64::MAX];
        assert!(matches!(
            add_term(&mut small, 1, 1),
            Err(Error::Overflow { .. })
        ));
        let mut large = [1_u128, u128::MAX];
        assert!(matches!(
            add_term(&mut large, 1, 1),
            Err(Error::Overflow { .. })
        ));
        let mut exact = [2_u128, 3];
        add_term(&mut exact, 1, 1).unwrap();
        assert_eq!(exact, [2, 5]);
    }
}
