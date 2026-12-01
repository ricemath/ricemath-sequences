//! A guess of an integer linear recurrence from the first terms of a sequence.
//!
//! Status: planned. Row `GUESS-LINEAR-RECURRENCE` writes this module and its test file `tests/guess.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! OEIS references (A-numbers only; no OEIS data is used): none.
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn guess_linear_recurrence(seq: &[i128], out: &mut [i128], work: &mut [u64]) -> Result<Option<usize>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/guess.yaml` | `guess_linear_recurrence` | `values.tsv` |
//!
//! Input rules and results:
//! Checks in this order: `out.len() < seq.len()` (name `out`), `work.len() < 5 * seq.len() + 2`
//! (name `work`). `Ok(Some(L))` with `out[..L] = c_1, ..., c_L` (integers) when the method
//! finds the shortest recurrence `a_i = sum c_j a_(i-j)`, `2 L <= seq.len()`, and the check
//! over i128 holds for every term; `Ok(None)` otherwise (no integer recurrence of that
//! length, a rational one such as `a_i = a_(i-1) / 2`, or too few terms). All zeros and the
//! empty sequence give `Some(0)`. Overflow rule: in the final check each product and partial
//! sum is a checked i128 step; the first that does not fit is `Error::Overflow` (the fixture
//! holds such a row: `2^126 + i`).
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! 1. P1 = 2^61 - 1, P2 = 2^31 - 1 (both prime). Reduce seq mod P1 (rem_euclid) into work,
//!    run crate::berlekamp_massey::berlekamp_massey (the row SEQ-BERLEKAMP-MASSEY) with the
//!    rest of work; L1 and coefficients r1. If 2 L1 > seq.len(): None.
//! 2. The same mod P2: L2, r2 (keep r1 in work). L2 != L1: None.
//! 3. CRT lift of each coefficient: x = r1 + P1 * (((r2 - r1) mod P2) * inv(P1 mod P2) mod P2),
//!    0 <= x < P1 P2 (< 2^92); c = x - P1 P2 when x > P1 P2 / 2 (the symmetric residue).
//! 4. Check: for i = L..len, sum over j = 1..=L (ascending) of c_j * seq[i - j], checked i128;
//!    a mismatch gives None. Write c into out and return Some(L).
//! The fixture route O is the exact Berlekamp-Massey over the rationals; the generator also
//! runs this method in Python and stops where the two differ (except the overflow rule).
//! ```
