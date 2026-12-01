//! The sealed output trait [`Uint`] for `u64` and `u128`.

use core::fmt::{Debug, Display};

use crate::error::{Error, overflow};

mod sealed {
    pub trait Sealed {}
    impl Sealed for u64 {}
    impl Sealed for u128 {}
}

/// An unsigned output type of the generic functions: `u64` or `u128` (sealed).
///
/// Every generic function computes in `u128` with checked arithmetic and converts the
/// result with [`Uint::from_u128`]. A result that does not fit `Self` is
/// [`Error::Overflow`], so `u64` and `u128` give the same value wherever both can hold it.
pub trait Uint: sealed::Sealed + Copy + Debug + Display + Ord + Default + Send + Sync {
    /// The number of bits of the type.
    const BITS: u32;
    /// The largest value of the type, as `u128`.
    const MAX_U128: u128;
    /// The value `v`, or `None` when it does not fit.
    fn from_u128(v: u128) -> Option<Self>;
    /// The value as `u128` (exact).
    fn to_u128(self) -> u128;
}

impl Uint for u64 {
    const BITS: u32 = 64;
    const MAX_U128: u128 = 0xFFFF_FFFF_FFFF_FFFF;
    fn from_u128(v: u128) -> Option<Self> {
        u64::try_from(v).ok()
    }
    fn to_u128(self) -> u128 {
        u128::from(self)
    }
}

impl Uint for u128 {
    const BITS: u32 = 128;
    const MAX_U128: u128 = u128::MAX;
    fn from_u128(v: u128) -> Option<Self> {
        Some(v)
    }
    fn to_u128(self) -> u128 {
        self
    }
}

/// `v` as `T`, or `Error::Overflow` with the reason.
pub(crate) fn fit<T: Uint>(v: u128, reason: &'static str) -> Result<T, Error> {
    T::from_u128(v).ok_or(overflow(reason))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_refuses_a_value_above_the_type() {
        assert_eq!(fit::<u64>(u128::from(u64::MAX), "r"), Ok(u64::MAX));
        assert_eq!(
            fit::<u64>(u128::from(u64::MAX) + 1, "r"),
            Err(overflow("r"))
        );
        assert_eq!(fit::<u128>(u128::MAX, "r"), Ok(u128::MAX));
        assert_eq!(<u64 as Uint>::MAX_U128.count_ones(), <u64 as Uint>::BITS);
        assert_eq!(7_u64.to_u128(), 7);
    }
}
