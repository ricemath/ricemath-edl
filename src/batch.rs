//! Batch calls: slices in, a slice out, typed length errors.
//!
//! A batch call takes one slice for each input (and the settings or the set when the plain function uses
//! them) and writes the results into a slice of the caller. The result slice has the length of each input
//! slice; a different length gives [`BatchError`] and nothing is written. The scalar function is the
//! definition: each result element has the same bits as the plain function for that element. An element with
//! an invalid input gets NaN; the call returns the first such index with the error of the plain function.
//! The call works in chunks of at most 64 elements on the stack and allocates no memory.

mod kernel;

pub use kernel::batch_kernel;

use crate::error::Error;
use crate::heating::ConvectiveSet;
use crate::settings::Settings;
use core::fmt;

/// The error of a batch call with slices of different lengths.
///
/// ```
/// use ricemath_edl::batch::{descent_rate_batch, BatchError};
/// let mut out = [0.0; 2];
/// let e = descent_rate_batch(&[1.0, 1.0], &[9.8], &[1.2, 1.2], &[4.0, 4.0], &mut out);
/// assert_eq!(e, Err(BatchError::LengthMismatch { argument: "gravity", expected: 2, found: 1 }));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice does not have the length of the result slice.
    LengthMismatch {
        /// Name of the input argument.
        argument: &'static str,
        /// Length of the result slice.
        expected: usize,
        /// Length of the input slice.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                argument,
                expected,
                found,
            } => write!(
                f,
                "slice `{argument}` has length {found}, the result slice has length {expected}"
            ),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for BatchError {}

/// The first element of a batch call with an invalid input, with the error of the plain function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementError {
    /// Index of the element. Its result is NaN.
    pub index: usize,
    /// The error that the plain function gives for this element.
    pub error: Error,
}

/// The result of a batch call: `Ok(None)` when each element is valid.
pub type BatchResult = Result<Option<ElementError>, BatchError>;

/// Batch form of [`crate::entry::ballistic_entry_speed`]: one result for each element, bit for bit as the plain call.
///
/// The slices `entry_speed, entry_angle, density, scale_height, ballistic_coefficient` and `out` have the same length. An element with an invalid input gets NaN in `out`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has not the length of `out` (nothing is written). `Ok(Some(e))`
/// holds the first invalid element and the error of the plain function; `Ok(None)` means each element is valid.
///
/// ```
/// let mut out = [0.0; 2];
/// let r = ricemath_edl::batch::ballistic_entry_speed_batch(&[11000.0, 11000.0], &[-0.1134, -0.1134], &[0.0, 0.0], &[7200.0, 7200.0], &[300.0, 300.0], &mut out);
/// assert_eq!(r, Ok(None));
/// assert_eq!(out, [11000.0, 11000.0]);
/// ```
pub fn ballistic_entry_speed_batch(
    entry_speed: &[f64],
    entry_angle: &[f64],
    density: &[f64],
    scale_height: &[f64],
    ballistic_coefficient: &[f64],
    out: &mut [f64],
) -> BatchResult {
    kernel::run(
        [
            "entry_speed",
            "entry_angle",
            "density",
            "scale_height",
            "ballistic_coefficient",
        ],
        [
            entry_speed,
            entry_angle,
            density,
            scale_height,
            ballistic_coefficient,
        ],
        out,
        |v| crate::entry::ballistic_entry_speed(v[0], v[1], v[2], v[3], v[4]),
    )
}

/// Batch form of [`crate::heating::convective_heat_flux`]: one result for each element, bit for bit as the plain call.
///
/// The slices `density, speed, nose_radius` and `out` have the same length. An element with an invalid input gets NaN in `out`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has not the length of `out` (nothing is written). `Ok(Some(e))`
/// holds the first invalid element and the error of the plain function; `Ok(None)` means each element is valid.
///
/// ```
/// let mut out = [0.0; 2];
/// let r = ricemath_edl::batch::convective_heat_flux_batch(&ricemath_edl::heating::SUTTON_GRAVES_MARS, &[1e-4, 1e-4], &[5000.0, 5000.0], &[1.0, 1.0], &mut out);
/// assert_eq!(r, Ok(None));
/// assert_eq!(out[0], out[1]);
/// assert!(out[0] > 0.0);
/// ```
pub fn convective_heat_flux_batch(
    set: &ConvectiveSet,
    density: &[f64],
    speed: &[f64],
    nose_radius: &[f64],
    out: &mut [f64],
) -> BatchResult {
    kernel::run(
        ["density", "speed", "nose_radius"],
        [density, speed, nose_radius],
        out,
        |v| crate::heating::convective_heat_flux(v[0], v[1], v[2], set),
    )
}

/// Batch form of [`crate::plasma::plasma_attenuation_db_per_m_with`]: one result for each element, bit for bit as the plain call.
///
/// The slices `electron_density, frequency, collision_frequency` and `out` have the same length. An element with an invalid input gets NaN in `out`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has not the length of `out` (nothing is written). `Ok(Some(e))`
/// holds the first invalid element and the error of the plain function; `Ok(None)` means each element is valid.
///
/// ```
/// let mut out = [0.0; 1];
/// let r = ricemath_edl::batch::plasma_attenuation_db_per_m_batch(&ricemath_edl::Settings::DEFAULT, &[1e17], &[2.2875e9], &[1e9], &mut out);
/// assert_eq!(r, Ok(None));
/// assert!((out[0] / 305.581984931 - 1.0).abs() < 1e-9);
/// ```
pub fn plasma_attenuation_db_per_m_batch(
    settings: &Settings,
    electron_density: &[f64],
    frequency: &[f64],
    collision_frequency: &[f64],
    out: &mut [f64],
) -> BatchResult {
    kernel::run(
        ["electron_density", "frequency", "collision_frequency"],
        [electron_density, frequency, collision_frequency],
        out,
        |v| crate::plasma::plasma_attenuation_db_per_m_with(settings, v[0], v[1], v[2]),
    )
}

/// Batch form of [`crate::plasma::plasma_frequency_with`]: one result for each element, bit for bit as the plain call.
///
/// The slices `electron_density` and `out` have the same length. An element with an invalid input gets NaN in `out`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has not the length of `out` (nothing is written). `Ok(Some(e))`
/// holds the first invalid element and the error of the plain function; `Ok(None)` means each element is valid.
///
/// ```
/// let mut out = [0.0; 1];
/// let r = ricemath_edl::batch::plasma_frequency_batch(&ricemath_edl::Settings::DEFAULT, &[1e18], &mut out);
/// assert_eq!(r, Ok(None));
/// assert!((out[0] / 8978662811.33 - 1.0).abs() < 1e-9);
/// ```
pub fn plasma_frequency_batch(
    settings: &Settings,
    electron_density: &[f64],
    out: &mut [f64],
) -> BatchResult {
    kernel::run(["electron_density"], [electron_density], out, |v| {
        crate::plasma::plasma_frequency_with(settings, v[0])
    })
}

/// Batch form of [`crate::parachute::descent_rate`]: one result for each element, bit for bit as the plain call.
///
/// The slices `mass, gravity, density, drag_area` and `out` have the same length. An element with an invalid input gets NaN in `out`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has not the length of `out` (nothing is written). `Ok(Some(e))`
/// holds the first invalid element and the error of the plain function; `Ok(None)` means each element is valid.
///
/// ```
/// let mut out = [0.0; 1];
/// let r = ricemath_edl::batch::descent_rate_batch(&[100.0], &[9.80665], &[1.225], &[40.0], &mut out);
/// assert_eq!(r, Ok(None));
/// assert!((out[0] - 6.3267007877).abs() < 1e-9);
/// ```
pub fn descent_rate_batch(
    mass: &[f64],
    gravity: &[f64],
    density: &[f64],
    drag_area: &[f64],
    out: &mut [f64],
) -> BatchResult {
    kernel::run(
        ["mass", "gravity", "density", "drag_area"],
        [mass, gravity, density, drag_area],
        out,
        |v| crate::parachute::descent_rate(v[0], v[1], v[2], v[3]),
    )
}

/// Batch form of [`crate::parachute::drag_area_for_rate`]: one result for each element, bit for bit as the plain call.
///
/// The slices `mass, gravity, density, rate` and `out` have the same length. An element with an invalid input gets NaN in `out`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has not the length of `out` (nothing is written). `Ok(Some(e))`
/// holds the first invalid element and the error of the plain function; `Ok(None)` means each element is valid.
///
/// ```
/// let mut out = [0.0; 1];
/// let r = ricemath_edl::batch::drag_area_for_rate_batch(&[100.0], &[9.80665], &[1.225], &[6.3267007877], &mut out);
/// assert_eq!(r, Ok(None));
/// assert!((out[0] - 40.0).abs() < 1e-6);
/// ```
pub fn drag_area_for_rate_batch(
    mass: &[f64],
    gravity: &[f64],
    density: &[f64],
    rate: &[f64],
    out: &mut [f64],
) -> BatchResult {
    kernel::run(
        ["mass", "gravity", "density", "rate"],
        [mass, gravity, density, rate],
        out,
        |v| crate::parachute::drag_area_for_rate(v[0], v[1], v[2], v[3]),
    )
}

/// Batch form of [`crate::parachute::canopy_diameter`]: one result for each element, bit for bit as the plain call.
///
/// The slices `drag_area, drag_coefficient` and `out` have the same length. An element with an invalid input gets NaN in `out`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has not the length of `out` (nothing is written). `Ok(Some(e))`
/// holds the first invalid element and the error of the plain function; `Ok(None)` means each element is valid.
///
/// ```
/// let mut out = [0.0; 1];
/// let r = ricemath_edl::batch::canopy_diameter_batch(&[40.0], &[0.8], &mut out);
/// assert_eq!(r, Ok(None));
/// assert!((out[0] - 7.9788456).abs() < 1e-6);
/// ```
pub fn canopy_diameter_batch(
    drag_area: &[f64],
    drag_coefficient: &[f64],
    out: &mut [f64],
) -> BatchResult {
    kernel::run(
        ["drag_area", "drag_coefficient"],
        [drag_area, drag_coefficient],
        out,
        |v| crate::parachute::canopy_diameter(v[0], v[1]),
    )
}

/// Batch form of [`crate::parachute::filling_time`]: one result for each element, bit for bit as the plain call.
///
/// The slices `fill_constant, nominal_diameter, speed` and `out` have the same length. An element with an invalid input gets NaN in `out`.
///
/// # Errors
/// `BatchError::LengthMismatch` when a slice has not the length of `out` (nothing is written). `Ok(Some(e))`
/// holds the first invalid element and the error of the plain function; `Ok(None)` means each element is valid.
///
/// ```
/// let mut out = [0.0; 1];
/// let r = ricemath_edl::batch::filling_time_batch(&[8.0], &[10.0], &[40.0], &mut out);
/// assert_eq!(r, Ok(None));
/// assert!((out[0] - 2.0).abs() < 1e-12);
/// ```
pub fn filling_time_batch(
    fill_constant: &[f64],
    nominal_diameter: &[f64],
    speed: &[f64],
    out: &mut [f64],
) -> BatchResult {
    kernel::run(
        ["fill_constant", "nominal_diameter", "speed"],
        [fill_constant, nominal_diameter, speed],
        out,
        |v| crate::parachute::filling_time(v[0], v[1], v[2]),
    )
}
