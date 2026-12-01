//! The error type of the crate and the shared input checks.

use core::fmt;

/// The error of every fallible function of the crate.
///
/// The input checks come first, in the order of the signature. A result that does not fit
/// the output type is [`Error::Overflow`]; the crate never returns a wrapped or saturated
/// value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is outside the domain of the function, or a buffer is too short.
    InvalidInput {
        /// The name of the argument, as in the signature.
        name: &'static str,
        /// Why the argument is refused.
        reason: &'static str,
    },
    /// The exact result (or, where the function doc says so, a stated intermediate value)
    /// does not fit the output type.
    Overflow {
        /// Which value does not fit.
        reason: &'static str,
    },
    /// The function has no value for these arguments (for example, no prime below 2).
    NoValue {
        /// Why there is no value.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::Overflow { reason } => write!(f, "overflow: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// `Error::InvalidInput` with the name and the reason.
pub(crate) const fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// `Error::Overflow` with the reason.
pub(crate) const fn overflow(reason: &'static str) -> Error {
    Error::Overflow { reason }
}

/// `Error::NoValue` with the reason.
pub(crate) const fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Refuses a buffer `name` shorter than `need`.
pub(crate) const fn check_len(name: &'static str, len: usize, need: usize) -> Result<(), Error> {
    if len < need {
        Err(invalid(name, "buffer too short"))
    } else {
        Ok(())
    }
}

/// The input helpers of the rows, kept live in the seed (see `crate::arith`).
type Helpers = (
    fn(&'static str, &'static str) -> Error,
    fn(&'static str) -> Error,
    fn(&'static str) -> Error,
    fn(&'static str, usize, usize) -> Result<(), Error>,
);
const _: Helpers = (invalid, overflow, no_value, check_len);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_make_the_variants() {
        assert_eq!(
            invalid("n", "r"),
            Error::InvalidInput {
                name: "n",
                reason: "r"
            }
        );
        assert_eq!(overflow("r"), Error::Overflow { reason: "r" });
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
        assert_eq!(
            check_len("out", 2, 3),
            Err(invalid("out", "buffer too short"))
        );
        assert_eq!(check_len("out", 3, 3), Ok(()));
    }
}
