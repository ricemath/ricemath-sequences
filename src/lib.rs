//! Named integer sequences in exact `u64` and `u128` arithmetic with checked overflow.
//!
//! Release 0.1 holds the Fibonacci and Lucas numbers (OEIS A000045, A000032), binomial,
//! Catalan, Bell and Stirling numbers, factorials, derangements, figurate numbers, the
//! partition numbers, primes, the multiplicative functions of number theory, the binomial,
//! Moebius and Euler transforms of a sequence, the Berlekamp-Massey algorithm over a prime
//! field, terms of linear recurrences, and a guess of an integer linear recurrence from the
//! first terms of a sequence. OEIS A-numbers are named as references only: no OEIS data is in
//! this crate, and every value of the tests is computed from the definitions.
//!
//! Every result is exact. A result that does not fit its type is [`Error::Overflow`], never a
//! wrapped or saturated value. The generic functions take the output type [`Uint`] (`u64` or
//! `u128`) and give the same value in both types wherever both can hold it.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`fibonacci`](mod@fibonacci) is written. Each other module holds the
//! description of the functions that a row writes; functions are called by their module path,
//! for example `ricemath_sequences::combinatorial::binomial`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a function
//! that makes a sequence fills a slice of the caller. It has no dependency.
//!
//! ```
//! use ricemath_sequences::{fibonacci, lucas};
//! assert_eq!(fibonacci::<u64>(90), Ok(2_880_067_194_370_816_120));
//! assert_eq!(lucas::<u128>(100), Ok(792_070_839_848_372_253_127));
//! assert!(fibonacci::<u64>(100).is_err()); // F(100) is above u64::MAX
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod arith;
mod error;
mod uint;

pub mod arithmetic;
pub mod berlekamp_massey;
pub mod combinatorial;
pub mod elementary;
pub mod euler_transform;
pub mod fibonacci;
pub mod guess;
pub mod linear_recurrence;
pub mod partitions;
pub mod primes;
pub mod transform;

pub use error::Error;
pub use uint::Uint;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use fibonacci::{fibonacci, fibonacci_index, fibonacci_into, lucas};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
