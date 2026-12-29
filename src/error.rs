//! The plain error type of the library.

use core::fmt;

/// The plain error of the library.
///
/// Each variant names the argument or setting that caused it.
///
/// ```
/// use ricemath_edl::Error;
/// let e = Error::OutOfRange { argument: "mass" };
/// assert_eq!(e.to_string(), "argument `mass` is outside its range");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is outside the range where the formula holds.
    OutOfRange {
        /// Name of the argument.
        argument: &'static str,
    },
    /// The result is not a finite number.
    NotFinite {
        /// Name of the argument that leads to the result.
        argument: &'static str,
    },
    /// A value in the settings is not finite or is outside its range.
    BadSetting {
        /// Key of the setting.
        setting: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange { argument } => {
                write!(f, "argument `{argument}` is outside its range")
            }
            Self::NotFinite { argument } => {
                write!(f, "the result is not finite for argument `{argument}`")
            }
            Self::BadSetting { setting } => write!(f, "setting `{setting}` is not valid"),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for Error {}
