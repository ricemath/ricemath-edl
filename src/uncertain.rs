//! Measured numbers, results with a standard deviation, and the budget form (`spec/uncertainty.md`).

use crate::error::Error;
use core::fmt;

/// A number with its standard deviation. A standard deviation of 0 is an exact number.
///
/// ```
/// use ricemath_edl::Measured;
/// let m = Measured::new(2.0, 0.1).unwrap();
/// assert_eq!((m.value(), m.std_dev()), (2.0, 0.1));
/// assert_eq!(Measured::exact(3.0).std_dev(), 0.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl Measured<f64> {
    /// Makes a measured number. The value is not checked: the function that receives it checks the range.
    ///
    /// # Errors
    /// `BadStdDev` when `std_dev` is negative, infinite or NaN.
    ///
    /// ```
    /// use ricemath_edl::Measured;
    /// assert!(Measured::new(1.0, -1.0).is_err());
    /// ```
    pub fn new(value: f64, std_dev: f64) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= 0.0 {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (standard deviation 0).
    ///
    /// ```
    /// use ricemath_edl::Measured;
    /// const C: Measured<f64> = Measured::exact(299_792_458.0);
    /// assert_eq!(C.value(), 299_792_458.0);
    /// ```
    #[must_use]
    pub const fn exact(value: f64) -> Self {
        Self {
            value,
            std_dev: 0.0,
        }
    }

    /// The value.
    ///
    /// ```
    /// assert_eq!(ricemath_edl::Measured::exact(1.5).value(), 1.5);
    /// ```
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    /// The standard deviation.
    ///
    /// ```
    /// assert_eq!(ricemath_edl::Measured::exact(1.5).std_dev(), 0.0);
    /// ```
    #[must_use]
    pub const fn std_dev(&self) -> f64 {
        self.std_dev
    }

    /// A measured number whose standard deviation is known to be valid (the tables of this crate).
    pub(crate) const fn known(value: f64, std_dev: f64) -> Self {
        Self { value, std_dev }
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of the input.
    NearLimit,
    /// An input is outside the range where the calibration set was fitted.
    OutsideCalibration,
}

/// A warning that names the input.
///
/// ```
/// use ricemath_edl::{Warning, WarningKind};
/// let w = Warning { kind: WarningKind::NearLimit, input: "mass" };
/// assert_eq!(w.to_string(), "near_limit: mass");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self.kind {
            WarningKind::NearLimit => "near_limit",
            WarningKind::OutsideCalibration => "outside_calibration",
        };
        write!(f, "{kind}: {}", self.input)
    }
}

/// A result with its standard deviation and an optional warning.
///
/// ```
/// use ricemath_edl::Uncertain;
/// let u = Uncertain { value: 1.5, std_dev: 0.5, warning: None };
/// assert_eq!(u.to_string(), "1.5 +/- 0.5");
/// ```
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// One output of a function that is not available, with the reason.
///
/// ```
/// let u = ricemath_edl::Unavailable { reason: "seam" };
/// assert_eq!(u.to_string(), "unavailable: seam");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of the forms with uncertainty.
///
/// ```
/// use ricemath_edl::UncertainError;
/// let e = UncertainError::BadStdDev { input: "mass" };
/// assert_eq!(e.to_string(), "std_dev of input `mass` is negative, infinite or NaN");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN (`input` is empty when not known).
    BadStdDev {
        /// Name of the input.
        input: &'static str,
    },
    /// The correlation matrix is refused.
    BadCorrelation {
        /// What is wrong with it.
        reason: &'static str,
    },
    /// The result is not available.
    Unavailable(Unavailable),
    /// The plain error of the function.
    Plain(Error),
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for UncertainError {}

/// The result of a `_propagate` form with one output.
///
/// ```
/// use ricemath_edl::{Propagated, Uncertain};
/// let p = Propagated { output: Uncertain { value: 2.0, std_dev: 0.0, warning: None }, gradient: [1.0, 2.0] };
/// assert_eq!(p.gradient.len(), 2);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative of the output for each input.
    pub gradient: [T; N],
}

/// The result of a `_budget` form: the three parts of the uncertainty and the total.
///
/// ```
/// use ricemath_edl::Budget;
/// let b = Budget { value: 1.0, from_inputs: 3.0, from_settings: 0.0, scatter: 4.0, total: 5.0, warning: None };
/// assert_eq!(b.total, 5.0);
/// ```
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budget<T> {
    /// The value.
    pub value: T,
    /// Standard deviation from the inputs of the caller.
    pub from_inputs: T,
    /// Standard deviation from the coefficients and other settings.
    pub from_settings: T,
    /// The intrinsic scatter of the relation.
    pub scatter: T,
    /// The square root of the sum of the squares of the three parts.
    pub total: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

/// Value, lower bound and upper bound (one standard deviation) of a quantity given in log10.
///
/// # Examples
/// ```
/// use ricemath_edl::{linear_from_log10, Measured};
/// let (v, lo, hi) = linear_from_log10(Measured::new(2.0, 0.1).unwrap());
/// assert!((v - 100.0).abs() < 1e-12 && lo < v && v < hi);
/// ```
#[must_use]
pub fn linear_from_log10(value_dex: Measured<f64>) -> (f64, f64, f64) {
    let v = value_dex.value();
    let s = value_dex.std_dev();
    (libm::exp10(v), libm::exp10(v - s), libm::exp10(v + s))
}

/// Changes a positive linear number to log10, with the standard deviation in dex (first order).
///
/// # Errors
/// `OutOfRange` for `value` when it is not finite and above 0.
///
/// ```
/// use ricemath_edl::{log10_from_linear, Measured};
/// let m = log10_from_linear(Measured::exact(1000.0)).unwrap();
/// assert!((m.value() - 3.0).abs() < 1e-12);
/// ```
pub fn log10_from_linear(value: Measured<f64>) -> Result<Measured<f64>, Error> {
    let v = value.value();
    if !(v.is_finite() && v > 0.0) {
        return Err(Error::OutOfRange { argument: "value" });
    }
    Ok(Measured::known(
        libm::log10(v),
        value.std_dev() / (v * core::f64::consts::LN_10),
    ))
}

// The helpers below are used by the function tasks that follow this one.

/// Square root of the sum of the squares.
#[expect(dead_code, reason = "kept for the next functions of the module")]
pub(crate) fn quadrature(parts: &[f64]) -> f64 {
    let mut sum = 0.0;
    for p in parts {
        sum += p * p;
    }
    libm::sqrt(sum)
}

/// The scatter part of a budget for a linear result: `ln(10) * value * scatter`.
#[expect(dead_code, reason = "kept for the next functions of the module")]
pub(crate) fn linear_scatter(value: f64, scatter_dex: f64) -> f64 {
    core::f64::consts::LN_10 * libm::fabs(value) * scatter_dex
}

impl Budget<f64> {
    /// Combines the three parts; `total` is the quadrature sum.
    #[expect(dead_code, reason = "kept for the next functions of the module")]
    pub(crate) fn from_parts(
        value: f64,
        from_inputs: f64,
        from_settings: f64,
        scatter: f64,
        warning: Option<Warning>,
    ) -> Self {
        Self {
            value,
            from_inputs,
            from_settings,
            scatter,
            total: quadrature(&[from_inputs, from_settings, scatter]),
            warning,
        }
    }
}
