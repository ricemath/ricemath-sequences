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
//! Every public function is re-exported at the crate root, and is also reachable by its
//! module path, for example `ricemath_sequences::binomial` and
//! `ricemath_sequences::combinatorial::binomial`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a function
//! that makes a sequence fills a slice of the caller.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_sequences::{fibonacci, lucas};
//! assert_eq!(fibonacci::<u64>(90), Ok(2_880_067_194_370_816_120));
//! assert_eq!(lucas::<u128>(100), Ok(792_070_839_848_372_253_127));
//! assert!(fibonacci::<u64>(100).is_err()); // F(100) is above u64::MAX
//! ```
//!
//! One function of each other module, called through the root:
//!
//! ```
//! use ricemath_sequences::{
//!     berlekamp_massey, binomial, binomial_transform, euler_transform, factorial,
//!     guess_linear_recurrence, linear_recurrence_nth, next_prime, partitions_into, totient,
//! };
//! assert_eq!(binomial::<u64>(10, 3), Ok(120));
//! assert_eq!(factorial::<u64>(10), Ok(3_628_800));
//! let mut p = [0_u64; 6];
//! partitions_into(&mut p).unwrap();
//! assert_eq!(p, [1, 1, 2, 3, 5, 7]);
//! assert_eq!(next_prime(14), Ok(17));
//! assert_eq!(totient(36), Ok(12));
//! let mut out = [0_i128; 3];
//! binomial_transform(&[1, 1, 1], &mut out).unwrap();
//! assert_eq!(out, [1, 2, 4]);
//! let mut b = [0_i128; 3];
//! euler_transform(&[1, 1, 1], &mut b, &mut [0; 3]).unwrap();
//! assert_eq!(b, [1, 2, 3]);
//! let mut coeffs = [0_u64; 6];
//! assert_eq!(berlekamp_massey(&[0, 1, 1, 2, 3, 5], 101, &mut coeffs, &mut [0; 14]), Ok(2));
//! assert_eq!(coeffs.first_chunk::<2>(), Some(&[1, 1]));
//! assert_eq!(linear_recurrence_nth(&[1, 1], &[0, 1], 10, &mut [0; 2]), Ok(55));
//! let mut g = [0_i128; 8];
//! assert_eq!(guess_linear_recurrence(&[0, 1, 1, 2, 3, 5, 8, 13], &mut g, &mut [0; 42]), Ok(Some(2)));
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod arith;
mod error;
mod number;
mod uint;

pub mod arithmetic;
pub mod berlekamp_massey;
pub mod combinatorial;
pub mod elementary;
pub mod euler_transform;
pub mod factor;
pub mod fibonacci;
pub mod guess;
pub mod linear_recurrence;
pub mod partitions;
pub mod primes;
pub mod transform;

pub use error::Error;
pub use number::{ExactNumber, Fraction};
pub use uint::Uint;

pub use arithmetic::{big_omega, divisor_count, divisor_sigma, mobius, omega, totient};
pub use berlekamp_massey::berlekamp_massey;
pub use combinatorial::{bell, binomial, catalan, stirling1, stirling2};
pub use elementary::{
    double_factorial, factorial, polygonal, polygonal_index, pyramidal, subfactorial,
};
pub use euler_transform::{euler_transform, inverse_euler_transform};
pub use fibonacci::{fibonacci, fibonacci_index, fibonacci_into, lucas};
pub use guess::guess_linear_recurrence;
pub use linear_recurrence::{linear_recurrence_nth, linear_recurrence_nth_mod};
pub use partitions::{distinct_partitions_into, partitions_into};
pub use primes::{is_prime, next_prime, nth_prime, prev_prime, primes_into};
pub use transform::{
    binomial_transform, inverse_binomial_transform, inverse_mobius_transform, mobius_transform,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
