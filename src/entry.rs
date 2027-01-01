//! Ballistic and lifting entry: speed, peak deceleration, glide range, the planar equations of motion and the entry corridor.
//!
//! Units are SI. A flight path angle is negative below the horizon. The closed forms of
//! [`ballistic_entry_speed`] and [`ballistic_peak_deceleration`] follow the method of Allen and Eggers
//! (straight path, gravity left out, exponential density); [`glide_speed`] and [`glide_range`] are the
//! equilibrium glide at a small angle. All forms are derived again from the equations in the doc of each
//! function. Citation of the methods: Allen and Eggers, NACA Report 1381; Chapman, NASA TR R-11 (approximate
//! analytical method); Chapman, corridor and guidance requirements for supercircular entry; read: none;
//! locator: missing.
//!
//! The functions [`entry_rates`], [`integrate_entry`] and [`entry_corridor`] have the plain form only. To get an
//! uncertainty for them, draw the inputs from their distributions, call the function for each draw and take the
//! standard deviation of the results (see `docs/pages/functions.md`).
#![expect(
    clippy::indexing_slicing,
    reason = "fixed-size arrays are indexed by constant or loop-bounded positions"
)]
#![expect(
    clippy::float_cmp,
    reason = "tests and exact fixtures compare bits on purpose"
)]

use crate::error::Error;
use crate::settings::Settings;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};
use core::f64::consts::{FRAC_PI_2, PI};

// ---------------------------------------------------------------------------------------------
// Ranges and the generic propagation
// ---------------------------------------------------------------------------------------------

/// An interval of valid values with open or closed ends.
#[derive(Clone, Copy)]
pub(crate) struct Interval {
    pub(crate) lo: f64,
    pub(crate) hi: f64,
    pub(crate) lo_closed: bool,
    pub(crate) hi_closed: bool,
}

impl Interval {
    pub(crate) fn contains(&self, v: f64) -> bool {
        v.is_finite()
            && (v > self.lo || (self.lo_closed && v == self.lo))
            && (v < self.hi || (self.hi_closed && v == self.hi))
    }

    /// True when `v` plus or minus two standard deviations leaves the interval.
    fn near_limit(&self, v: f64, sd: f64) -> bool {
        let (a, b) = (v - 2.0 * sd, v + 2.0 * sd);
        !(self.contains(a) && self.contains(b))
    }
}

pub(crate) const POSITIVE: Interval = Interval {
    lo: 0.0,
    hi: f64::INFINITY,
    lo_closed: false,
    hi_closed: false,
};
pub(crate) const NON_NEGATIVE: Interval = Interval {
    lo: 0.0,
    hi: f64::INFINITY,
    lo_closed: true,
    hi_closed: false,
};
const ANY: Interval = Interval {
    lo: f64::NEG_INFINITY,
    hi: f64::INFINITY,
    lo_closed: false,
    hi_closed: false,
};
/// Flight path angle of a ballistic entry: from straight down (included) to the horizon (excluded).
const ENTRY_ANGLE: Interval = Interval {
    lo: -FRAC_PI_2,
    hi: 0.0,
    lo_closed: true,
    hi_closed: false,
};
const BANK: Interval = Interval {
    lo: -PI,
    hi: PI,
    lo_closed: true,
    hi_closed: true,
};

pub(crate) fn check(v: f64, range: Interval, argument: &'static str) -> Result<(), Error> {
    if range.contains(v) {
        Ok(())
    } else {
        Err(Error::OutOfRange { argument })
    }
}

pub(crate) fn finite(v: f64, argument: &'static str) -> Result<f64, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NotFinite { argument })
    }
}

fn propagated_std_dev<const N: usize>(
    gradient: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    extra_var: f64,
) -> Result<f64, UncertainError> {
    let mut var = extra_var;
    for i in 0..N {
        if std_devs[i] == 0.0 {
            continue;
        }
        for j in 0..N {
            if std_devs[j] == 0.0 {
                continue;
            }
            let r = match correlation {
                Some(r) => r[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            if r == 0.0 {
                continue;
            }
            var += gradient[i] * gradient[j] * std_devs[i] * std_devs[j] * r;
        }
    }
    if var.is_finite() {
        return Ok(libm::sqrt(var.max(0.0)));
    }

    let mut scale = 0.0_f64;
    for i in 0..N {
        let contribution = gradient[i] * std_devs[i];
        if !contribution.is_finite() {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the uncertainty is not finite",
            }));
        }
        scale = scale.max(contribution.abs());
    }
    if scale == 0.0 {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the uncertainty is not finite",
        }));
    }
    let mut scaled_var = extra_var / scale / scale;
    for i in 0..N {
        for j in 0..N {
            let r = match correlation {
                Some(r) => r[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            if std_devs[i] == 0.0 || std_devs[j] == 0.0 || r == 0.0 {
                continue;
            }
            scaled_var +=
                (gradient[i] * std_devs[i] / scale) * (gradient[j] * std_devs[j] / scale) * r;
        }
    }
    if !scaled_var.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the uncertainty is not finite",
        }));
    }
    Ok(scale * libm::sqrt(scaled_var.max(0.0)))
}

// exact-ok-begin: tolerances of the semidefinite check
const PIVOT_TOLERANCE: f64 = 1e-12;
const COUPLING_TOLERANCE: f64 = 1e-9;
// exact-ok-end

fn correlation_ok<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    for i in 0..N {
        if r[i][i] != 1.0 {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for j in 0..i {
            if !(r[i][j].is_finite() && r[i][j] == r[j][i]) {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric",
                });
            }
        }
    }
    // Positive semidefinite: LDL^T with a tolerance for the pivots.
    let mut l = [[0.0_f64; N]; N];
    let mut d = [0.0_f64; N];
    for j in 0..N {
        let mut dj = r[j][j];
        for k in 0..j {
            dj -= l[j][k] * l[j][k] * d[k];
        }
        if dj < -PIVOT_TOLERANCE {
            return Err(UncertainError::BadCorrelation {
                reason: "is not positive semidefinite",
            });
        }
        d[j] = if dj < PIVOT_TOLERANCE { 0.0 } else { dj };
        for i in (j + 1)..N {
            let mut s = r[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k] * d[k];
            }
            if d[j] == 0.0 {
                if s.abs() > COUPLING_TOLERANCE {
                    return Err(UncertainError::BadCorrelation {
                        reason: "is not positive semidefinite",
                    });
                }
                l[i][j] = 0.0;
            } else {
                l[i][j] = s / d[j];
            }
        }
    }
    Ok(())
}

/// The first order propagation of spec/uncertainty.md section 3. `extra_var` is the variance from settings.
pub(crate) fn propagate<const N: usize>(
    value: f64,
    gradient: [f64; N],
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    ranges: &[Interval; N],
    names: &[&'static str; N],
    extra_var: f64,
) -> Result<Propagated<f64, N>, UncertainError> {
    for i in 0..N {
        let sd = std_devs[i];
        if !(sd.is_finite() && sd >= 0.0) {
            return Err(UncertainError::BadStdDev { input: names[i] });
        }
    }
    if let Some(r) = correlation {
        correlation_ok(r)?;
    }
    for i in 0..N {
        if std_devs[i] != 0.0 && !gradient[i].is_finite() {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the derivative is not finite at this point",
            }));
        }
    }
    let std_dev = propagated_std_dev(&gradient, std_devs, correlation, extra_var)?;
    let mut warning = None;
    for i in 0..N {
        if ranges[i].near_limit(values[i], std_devs[i]) && std_devs[i] > 0.0 {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: names[i],
            });
            break;
        }
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev,
            warning,
        },
        gradient,
    })
}

/// The `_u` and `_propagate` forms of a function without settings.
macro_rules! forms {
    ($plain:ident, $u:ident, $prop:ident, $core:ident, $n:literal, [$($a:ident),+], $names:expr, $ranges:expr) => {
        #[doc = concat!("The form of [`", stringify!($plain), "`] with one [`Measured`] for each input, in the same order.\n\n# Errors\n`UncertainError::Plain` as the plain call; `BadStdDev` for a bad standard deviation; `Unavailable` when a derivative is not finite.\n\nThe result has a `near_limit` warning when an input plus or minus 2 standard deviations leaves its range.")]
        pub fn $u($($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            let values = [$($a.value()),+];
            let std_devs = [$($a.std_dev()),+];
            Ok($prop(&values, &std_devs, None)?.output)
        }

        #[doc = concat!("The low-level form of [`", stringify!($plain), "`]: correlated inputs and the full gradient.\n\n# Errors\nAs the `_u` form; `BadCorrelation` for a correlation matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite.")]
        pub fn $prop(
            values: &[f64; $n],
            std_devs: &[f64; $n],
            correlation: Option<&[[f64; $n]; $n]>,
        ) -> Result<Propagated<f64, $n>, UncertainError> {
            let (value, gradient) = $core(values)?;
            propagate(value, gradient, values, std_devs, correlation, &$ranges, &$names, 0.0)
        }
    };
}

// ---------------------------------------------------------------------------------------------
// a. Ballistic coefficient
// ---------------------------------------------------------------------------------------------

fn bc_core(v: &[f64; 3]) -> Result<(f64, [f64; 3]), Error> {
    let [mass, cd, area] = *v;
    check(mass, POSITIVE, "mass")?;
    check(cd, POSITIVE, "drag_coefficient")?;
    check(area, POSITIVE, "area")?;
    let beta = finite(mass / (cd * area), "mass")?;
    Ok((beta, [1.0 / (cd * area), -beta / cd, -beta / area]))
}

/// Ballistic coefficient `beta = m / (Cd A)` in kg/m^2 (derived from the definition).
///
/// `mass` in kg, `drag_coefficient` (no unit) and `area` in m^2; each above 0.
///
/// # Errors
/// `OutOfRange` for an argument that is not above 0 or not finite; `NotFinite` for an overflow.
///
/// ```
/// let beta = ricemath_edl::entry::ballistic_coefficient(1000.0, 1.0, 2.0).unwrap();
/// assert_eq!(beta, 500.0);
/// ```
pub fn ballistic_coefficient(mass: f64, drag_coefficient: f64, area: f64) -> Result<f64, Error> {
    Ok(bc_core(&[mass, drag_coefficient, area])?.0)
}

forms!(
    ballistic_coefficient,
    ballistic_coefficient_u,
    ballistic_coefficient_propagate,
    bc_core,
    3,
    [mass, drag_coefficient, area],
    ["mass", "drag_coefficient", "area"],
    [POSITIVE, POSITIVE, POSITIVE]
);

// ---------------------------------------------------------------------------------------------
// b. Ballistic entry speed
// ---------------------------------------------------------------------------------------------

fn bes_core(v: &[f64; 5]) -> Result<(f64, [f64; 5]), Error> {
    let [ve, ga, rho, h, beta] = *v;
    check(ve, POSITIVE, "entry_speed")?;
    check(ga, ENTRY_ANGLE, "entry_angle")?;
    check(rho, NON_NEGATIVE, "density")?;
    check(h, POSITIVE, "scale_height")?;
    check(beta, POSITIVE, "ballistic_coefficient")?;
    let s = libm::sin(ga);
    let c = libm::cos(ga);
    let e = rho * h / (2.0 * beta * s);
    let ex = libm::exp(e);
    let speed = finite(ve * ex, "entry_speed")?;
    let grad = [
        ex,
        -speed * e * c / s,
        speed * h / (2.0 * beta * s),
        speed * e / h,
        -speed * e / beta,
    ];
    Ok((speed, grad))
}

/// Speed on a straight ballistic entry, `V = V_E exp(rho H / (2 beta sin g_E))` in m/s.
///
/// Derived: straight path, gravity left out, exponential density (the method of Allen and Eggers; read: none;
/// locator: missing). `entry_speed` in m/s (above 0), `entry_angle` in rad (from -pi/2 up to, not including, 0),
/// `density` in kg/m^3 (0 or more) at the point, `scale_height` in m and `ballistic_coefficient` in kg/m^2.
///
/// # Errors
/// `OutOfRange` for an argument outside its range (an angle of 0 or above is refused); `NotFinite`.
///
/// ```
/// use ricemath_edl::entry::ballistic_entry_speed;
/// let v = ballistic_entry_speed(11000.0, -0.1134, 0.0, 7200.0, 300.0).unwrap();
/// assert_eq!(v, 11000.0); // no air: no change of speed
/// ```
pub fn ballistic_entry_speed(
    entry_speed: f64,
    entry_angle: f64,
    density: f64,
    scale_height: f64,
    ballistic_coefficient: f64,
) -> Result<f64, Error> {
    Ok(bes_core(&[
        entry_speed,
        entry_angle,
        density,
        scale_height,
        ballistic_coefficient,
    ])?
    .0)
}

forms!(
    ballistic_entry_speed,
    ballistic_entry_speed_u,
    ballistic_entry_speed_propagate,
    bes_core,
    5,
    [
        entry_speed,
        entry_angle,
        density,
        scale_height,
        ballistic_coefficient
    ],
    [
        "entry_speed",
        "entry_angle",
        "density",
        "scale_height",
        "ballistic_coefficient"
    ],
    [POSITIVE, ENTRY_ANGLE, NON_NEGATIVE, POSITIVE, POSITIVE]
);

// ---------------------------------------------------------------------------------------------
// c. Peak deceleration
// ---------------------------------------------------------------------------------------------

fn pd_core(v: &[f64; 3]) -> Result<(f64, [f64; 3]), Error> {
    let [ve, ga, h] = *v;
    check(ve, POSITIVE, "entry_speed")?;
    check(ga, ENTRY_ANGLE, "entry_angle")?;
    check(h, POSITIVE, "scale_height")?;
    let e = libm::exp(1.0);
    let s = libm::sin(ga);
    let c = libm::cos(ga);
    let a = finite(-ve * ve * s / (2.0 * e * h), "entry_speed")?;
    Ok((a, [-ve * s / (e * h), -ve * ve * c / (2.0 * e * h), -a / h]))
}

/// Peak deceleration of a ballistic entry, `-V_E^2 sin g_E / (2 e H)` in m/s^2.
///
/// Derived (Allen and Eggers; read: none; locator: missing). The peak does not depend on the ballistic
/// coefficient. Use [`ballistic_peak_deceleration_g`] for g, and [`ballistic_peak_with_surface`] when the peak may
/// lie below the surface. `entry_speed` in m/s, `entry_angle` in rad (-pi/2 up to, not including, 0),
/// `scale_height` in m.
///
/// # Errors
/// `OutOfRange` for an argument outside its range; `NotFinite`.
///
/// ```
/// let a = ricemath_edl::entry::ballistic_peak_deceleration(11000.0, -6.5_f64.to_radians(), 7200.0).unwrap();
/// assert!((a / 9.80665 - 35.683).abs() < 1e-3);
/// ```
pub fn ballistic_peak_deceleration(
    entry_speed: f64,
    entry_angle: f64,
    scale_height: f64,
) -> Result<f64, Error> {
    Ok(pd_core(&[entry_speed, entry_angle, scale_height])?.0)
}

forms!(
    ballistic_peak_deceleration,
    ballistic_peak_deceleration_u,
    ballistic_peak_deceleration_propagate,
    pd_core,
    3,
    [entry_speed, entry_angle, scale_height],
    ["entry_speed", "entry_angle", "scale_height"],
    [POSITIVE, ENTRY_ANGLE, POSITIVE]
);

fn gravity(settings: &Settings) -> Result<Measured<f64>, Error> {
    let g = settings.standard_gravity;
    if POSITIVE.contains(g.value()) && g.std_dev().is_finite() && g.std_dev() >= 0.0 {
        Ok(g)
    } else {
        Err(Error::BadSetting {
            setting: "standard_gravity",
        })
    }
}

/// Peak deceleration in g with the default settings (`standard_gravity`).
///
/// # Errors
/// As [`ballistic_peak_deceleration`].
///
/// ```
/// let g = ricemath_edl::entry::ballistic_peak_deceleration_g(11000.0, -6.5_f64.to_radians(), 7200.0).unwrap();
/// assert!((g - 35.683).abs() < 1e-3);
/// ```
pub fn ballistic_peak_deceleration_g(
    entry_speed: f64,
    entry_angle: f64,
    scale_height: f64,
) -> Result<f64, Error> {
    ballistic_peak_deceleration_g_with(&Settings::DEFAULT, entry_speed, entry_angle, scale_height)
}

/// Peak deceleration in g with the settings of the caller.
///
/// # Errors
/// As [`ballistic_peak_deceleration`]; `BadSetting` when `standard_gravity` is not valid.
///
/// ```
/// use ricemath_edl::{Settings, entry::ballistic_peak_deceleration_g_with};
/// let g = ballistic_peak_deceleration_g_with(&Settings::DEFAULT, 11000.0, -0.1, 7200.0).unwrap();
/// assert!(g > 0.0);
/// ```
pub fn ballistic_peak_deceleration_g_with(
    settings: &Settings,
    entry_speed: f64,
    entry_angle: f64,
    scale_height: f64,
) -> Result<f64, Error> {
    let g0 = gravity(settings)?.value();
    Ok(pd_core(&[entry_speed, entry_angle, scale_height])?.0 / g0)
}

/// The form of [`ballistic_peak_deceleration_g`] with one [`Measured`] for each input.
///
/// # Errors
/// As the plain call; `BadStdDev`.
///
/// ```
/// use ricemath_edl::{Measured, Settings, entry::ballistic_peak_deceleration_g_u};
/// let r = ballistic_peak_deceleration_g_u(
///     &Settings::DEFAULT,
///     Measured::new(11000.0, 100.0).unwrap(),
///     Measured::new(-0.1134, 0.002).unwrap(),
///     Measured::exact(7200.0),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
pub fn ballistic_peak_deceleration_g_u(
    settings: &Settings,
    entry_speed: Measured<f64>,
    entry_angle: Measured<f64>,
    scale_height: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let values = [
        entry_speed.value(),
        entry_angle.value(),
        scale_height.value(),
    ];
    let std_devs = [
        entry_speed.std_dev(),
        entry_angle.std_dev(),
        scale_height.std_dev(),
    ];
    Ok(ballistic_peak_deceleration_g_propagate(settings, &values, &std_devs, None)?.output)
}

/// The low-level form of [`ballistic_peak_deceleration_g`]; the standard deviation of `standard_gravity` adds
/// its part to the variance.
///
/// # Errors
/// As [`ballistic_peak_deceleration_g_u`]; `BadCorrelation`.
///
/// ```
/// use ricemath_edl::{Settings, entry::ballistic_peak_deceleration_g_propagate};
/// let p = ballistic_peak_deceleration_g_propagate(
///     &Settings::DEFAULT, &[11000.0, -0.1, 7200.0], &[0.0; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
pub fn ballistic_peak_deceleration_g_propagate(
    settings: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let g0 = gravity(settings)?;
    let (a, grad) = pd_core(values)?;
    let value = a / g0.value();
    let gradient = [
        grad[0] / g0.value(),
        grad[1] / g0.value(),
        grad[2] / g0.value(),
    ];
    let part = value / g0.value() * g0.std_dev();
    propagate(
        value,
        gradient,
        values,
        std_devs,
        correlation,
        &[POSITIVE, ENTRY_ANGLE, POSITIVE],
        &["entry_speed", "entry_angle", "scale_height"],
        part * part,
    )
}

fn ppd_core(v: &[f64; 3]) -> Result<(f64, [f64; 3]), Error> {
    let [beta, ga, h] = *v;
    check(beta, POSITIVE, "ballistic_coefficient")?;
    check(ga, ENTRY_ANGLE, "entry_angle")?;
    check(h, POSITIVE, "scale_height")?;
    let s = libm::sin(ga);
    let c = libm::cos(ga);
    let rho = finite(-beta * s / h, "ballistic_coefficient")?;
    Ok((rho, [-s / h, -beta * c / h, -rho / h]))
}

/// Density at the peak deceleration of a ballistic entry, `-beta sin g_E / H` in kg/m^3.
///
/// Derived (Allen and Eggers; read: none; locator: missing). `ballistic_coefficient` in kg/m^2,
/// `entry_angle` in rad (-pi/2 up to, not including, 0), `scale_height` in m.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let rho = ricemath_edl::entry::ballistic_peak_density(300.0, -std::f64::consts::FRAC_PI_2, 7000.0).unwrap();
/// assert!((rho - 300.0 / 7000.0).abs() < 1e-15);
/// ```
pub fn ballistic_peak_density(
    ballistic_coefficient: f64,
    entry_angle: f64,
    scale_height: f64,
) -> Result<f64, Error> {
    Ok(ppd_core(&[ballistic_coefficient, entry_angle, scale_height])?.0)
}

forms!(
    ballistic_peak_density,
    ballistic_peak_density_u,
    ballistic_peak_density_propagate,
    ppd_core,
    3,
    [ballistic_coefficient, entry_angle, scale_height],
    ["ballistic_coefficient", "entry_angle", "scale_height"],
    [POSITIVE, ENTRY_ANGLE, POSITIVE]
);

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "the signature is kept for the public call form"
)]
fn pps_core(v: &[f64; 1]) -> Result<(f64, [f64; 1]), Error> {
    check(v[0], POSITIVE, "entry_speed")?;
    let k = libm::exp(-0.5);
    Ok((v[0] * k, [k]))
}

/// Speed at the peak deceleration of a ballistic entry, `V_E exp(-1/2)` in m/s.
///
/// Derived (Allen and Eggers; read: none; locator: missing). `entry_speed` in m/s, above 0.
///
/// # Errors
/// `OutOfRange` for a speed that is not above 0.
///
/// ```
/// let v = ricemath_edl::entry::ballistic_peak_speed(11000.0).unwrap();
/// assert!((v / 11000.0 - 0.6065306597).abs() < 1e-10);
/// ```
pub fn ballistic_peak_speed(entry_speed: f64) -> Result<f64, Error> {
    Ok(pps_core(&[entry_speed])?.0)
}

forms!(
    ballistic_peak_speed,
    ballistic_peak_speed_u,
    ballistic_peak_speed_propagate,
    pps_core,
    1,
    [entry_speed],
    ["entry_speed"],
    [POSITIVE]
);

/// The result of [`ballistic_peak_with_surface`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallisticPeak {
    /// True when the peak lies in the air (the peak density is at most the surface density).
    pub reached: bool,
    /// Density where the deceleration is largest above the surface, kg/m^3.
    pub density: f64,
    /// Speed there, m/s.
    pub speed: f64,
    /// Deceleration there, m/s^2.
    pub deceleration: f64,
}

/// The largest deceleration of a ballistic entry that ends at a surface with density `surface_density`.
///
/// When the peak density `-beta sin g_E / H` is above the surface density, the peak is not reached: the answer
/// has `reached` false and the values at the surface, `rho V^2 / (2 beta)` with `V` from
/// [`ballistic_entry_speed`]. Derived (Allen and Eggers; read: none; locator: missing). This function has the
/// plain form only.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// use ricemath_edl::entry::ballistic_peak_with_surface;
/// let p = ballistic_peak_with_surface(7000.0, -0.2, 1.2, 8000.0, 1.0e5).unwrap();
/// assert!(!p.reached); // a dense body reaches the ground first
/// ```
pub fn ballistic_peak_with_surface(
    entry_speed: f64,
    entry_angle: f64,
    surface_density: f64,
    scale_height: f64,
    ballistic_coefficient: f64,
) -> Result<BallisticPeak, Error> {
    check(surface_density, NON_NEGATIVE, "surface_density")?;
    let peak_density = ppd_core(&[ballistic_coefficient, entry_angle, scale_height])?.0;
    if peak_density <= surface_density {
        let a = pd_core(&[entry_speed, entry_angle, scale_height])?.0;
        Ok(BallisticPeak {
            reached: true,
            density: peak_density,
            speed: pps_core(&[entry_speed])?.0,
            deceleration: a,
        })
    } else {
        let speed = bes_core(&[
            entry_speed,
            entry_angle,
            surface_density,
            scale_height,
            ballistic_coefficient,
        ])?
        .0;
        Ok(BallisticPeak {
            reached: false,
            density: surface_density,
            speed,
            deceleration: surface_density * speed * speed / (2.0 * ballistic_coefficient),
        })
    }
}

// ---------------------------------------------------------------------------------------------
// d. Equilibrium glide
// ---------------------------------------------------------------------------------------------

fn gs_core(v: &[f64; 6]) -> Result<(f64, [f64; 6]), Error> {
    let [r, g, rho, beta, ld, bank] = *v;
    check(r, POSITIVE, "radius")?;
    check(g, POSITIVE, "gravity")?;
    check(rho, NON_NEGATIVE, "density")?;
    check(beta, POSITIVE, "ballistic_coefficient")?;
    check(ld, NON_NEGATIVE, "ld")?;
    check(bank, BANK, "bank")?;
    let cb = libm::cos(bank);
    let sb = libm::sin(bank);
    let k = rho * r * ld * cb / (2.0 * beta);
    let d = 1.0 + k;
    if d <= 0.0 {
        return Err(Error::OutOfRange { argument: "bank" });
    }
    let speed = finite(libm::sqrt(g * r / d), "radius")?;
    let half = speed / (2.0 * d);
    let grad = [
        speed / (2.0 * r * d),
        speed / (2.0 * g),
        -half * r * ld * cb / (2.0 * beta),
        half * k / beta,
        -half * rho * r * cb / (2.0 * beta),
        half * rho * r * ld * sb / (2.0 * beta),
    ];
    Ok((speed, grad))
}

/// Speed of an equilibrium glide, `sqrt(g r / (1 + rho r ld cos(sigma) / (2 beta)))` in m/s.
///
/// Derived (equilibrium glide at a small angle; read: none; locator: missing). `radius` is the distance from
/// the centre of the planet in m, `gravity` in m/s^2 there, `density` in kg/m^3 (0 or more),
/// `ballistic_coefficient` in kg/m^2, `ld` the lift-to-drag ratio (0 or more), `bank` in rad (-pi to pi).
///
/// # Errors
/// `OutOfRange` for an argument outside its range, or for a bank and density that make the divisor 0 or
/// negative; `NotFinite`.
///
/// ```
/// let v = ricemath_edl::entry::glide_speed(6471000.0, 9.5, 0.0, 300.0, 1.2, 0.0).unwrap();
/// assert!((v - (9.5_f64 * 6471000.0).sqrt()).abs() < 1e-9); // no air: circular speed
/// ```
pub fn glide_speed(
    radius: f64,
    gravity: f64,
    density: f64,
    ballistic_coefficient: f64,
    ld: f64,
    bank: f64,
) -> Result<f64, Error> {
    Ok(gs_core(&[radius, gravity, density, ballistic_coefficient, ld, bank])?.0)
}

forms!(
    glide_speed,
    glide_speed_u,
    glide_speed_propagate,
    gs_core,
    6,
    [radius, gravity, density, ballistic_coefficient, ld, bank],
    [
        "radius",
        "gravity",
        "density",
        "ballistic_coefficient",
        "ld",
        "bank"
    ],
    [
        POSITIVE,
        POSITIVE,
        NON_NEGATIVE,
        POSITIVE,
        NON_NEGATIVE,
        BANK
    ]
);

fn gr_core(v: &[f64; 4]) -> Result<(f64, [f64; 4]), Error> {
    let [r, g, speed, ld] = *v;
    check(r, POSITIVE, "radius")?;
    check(g, POSITIVE, "gravity")?;
    check(speed, POSITIVE, "speed")?;
    check(ld, NON_NEGATIVE, "ld")?;
    let x = speed * speed / (g * r);
    if x >= 1.0 {
        return Err(Error::OutOfRange { argument: "speed" });
    }
    let l = -libm::log1p(-x);
    let range = finite(0.5 * r * ld * l, "speed")?;
    let q = 1.0 - x;
    let grad = [
        range / r - ld * x / (2.0 * q),
        -0.5 * r * ld * x / (g * q),
        r * ld * x / (speed * q),
        0.5 * r * l,
    ];
    Ok((range, grad))
}

/// Range of an equilibrium glide, `(r/2) ld ln(1 / (1 - V^2/(g r)))` in m.
///
/// Derived (equilibrium glide at a small angle; read: none; locator: missing). `radius` in m, `gravity` in
/// m/s^2, `speed` in m/s with `V^2 < g r`, `ld` the lift-to-drag ratio (0 or more).
///
/// # Errors
/// `OutOfRange` for an argument outside its range, or for `V^2 >= g r`; `NotFinite`.
///
/// ```
/// let l = ricemath_edl::entry::glide_range(6471000.0, 9.5, 6000.0, 1.2).unwrap();
/// assert!((l - 3420355.12677).abs() < 1e-3);
/// ```
pub fn glide_range(radius: f64, gravity: f64, speed: f64, ld: f64) -> Result<f64, Error> {
    Ok(gr_core(&[radius, gravity, speed, ld])?.0)
}

forms!(
    glide_range,
    glide_range_u,
    glide_range_propagate,
    gr_core,
    4,
    [radius, gravity, speed, ld],
    ["radius", "gravity", "speed", "ld"],
    [POSITIVE, POSITIVE, POSITIVE, NON_NEGATIVE]
);

// ---------------------------------------------------------------------------------------------
// e. Equations of motion
// ---------------------------------------------------------------------------------------------

/// Rates of the planar equations of motion, state `(r, theta, V, g_a)`, in the same order.
///
/// ```text
/// dr/dt = V sin g_a;  d(theta)/dt = V cos g_a / r
/// dV/dt = -rho V^2/(2 beta) - (mu/r^2) sin g_a
/// d(g_a)/dt = rho V ld cos(sigma)/(2 beta) - (mu/(r^2 V) - V/r) cos g_a
/// ```
///
/// Derived (planar point mass, lift and drag in the plane; read: none; locator: missing). `state` holds the
/// distance `r` from the centre in m (above 0), the angle along the ground in rad, the speed in m/s (above 0)
/// and the flight path angle in rad. `density` in kg/m^3 (0 or more), `ballistic_coefficient` in kg/m^2,
/// `ld` the lift-to-drag ratio, `bank` in rad, `mu` in m^3/s^2 (above 0). Plain form only.
///
/// # Errors
/// `OutOfRange` for an argument outside its range; `NotFinite`.
///
/// ```
/// let r = ricemath_edl::entry::entry_rates(&[7.0e6, 0.0, 7000.0, 0.0], 0.0, 100.0, 0.0, 0.0, 3.986e14).unwrap();
/// assert_eq!(r[0], 0.0);
/// ```
pub fn entry_rates(
    state: &[f64; 4],
    density: f64,
    ballistic_coefficient: f64,
    ld: f64,
    bank: f64,
    mu: f64,
) -> Result<[f64; 4], Error> {
    let [r, _theta, v, ga] = *state;
    check(r, POSITIVE, "state")?;
    check(v, POSITIVE, "state")?;
    check(ga, ANY, "state")?;
    check(density, NON_NEGATIVE, "density")?;
    check(ballistic_coefficient, POSITIVE, "ballistic_coefficient")?;
    check(ld, NON_NEGATIVE, "ld")?;
    check(bank, ANY, "bank")?;
    check(mu, POSITIVE, "mu")?;
    let out = rates(state, density, ballistic_coefficient, ld, bank, mu);
    for x in out {
        finite(x, "state")?;
    }
    Ok(out)
}

fn rates(state: &[f64; 4], rho: f64, beta: f64, ld: f64, bank: f64, mu: f64) -> [f64; 4] {
    let [r, _theta, v, ga] = *state;
    let (s, c) = (libm::sin(ga), libm::cos(ga));
    [
        v * s,
        v * c / r,
        -rho * v * v / (2.0 * beta) - mu / (r * r) * s,
        rho * v * ld * libm::cos(bank) / (2.0 * beta) - (mu / (r * r * v) - v / r) * c,
    ]
}

// ---------------------------------------------------------------------------------------------
// f. Integrator
// ---------------------------------------------------------------------------------------------

/// The planet, the atmosphere and the vehicle of [`integrate_entry`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntryModel {
    /// Gravitational parameter, m^3/s^2 (above 0).
    pub mu: f64,
    /// Radius of the surface, m (above 0).
    pub planet_radius: f64,
    /// Density at the surface, kg/m^3 (0 or more); the density is `rho_0 exp(-h/H)`.
    pub surface_density: f64,
    /// Scale height, m (above 0).
    pub scale_height: f64,
    /// Ballistic coefficient, kg/m^2 (above 0).
    pub ballistic_coefficient: f64,
    /// Lift-to-drag ratio (0 or more).
    pub ld: f64,
    /// Bank angle, rad.
    pub bank: f64,
}

impl EntryModel {
    fn validate(&self) -> Result<(), Error> {
        check(self.mu, POSITIVE, "mu")?;
        check(self.planet_radius, POSITIVE, "planet_radius")?;
        check(self.surface_density, NON_NEGATIVE, "surface_density")?;
        check(self.scale_height, POSITIVE, "scale_height")?;
        check(
            self.ballistic_coefficient,
            POSITIVE,
            "ballistic_coefficient",
        )?;
        check(self.ld, NON_NEGATIVE, "ld")?;
        check(self.bank, ANY, "bank")
    }

    fn density(&self, r: f64) -> f64 {
        self.surface_density * libm::exp(-(r - self.planet_radius) / self.scale_height)
    }

    fn rates(&self, s: &[f64; 4]) -> [f64; 4] {
        rates(
            s,
            self.density(s[0]),
            self.ballistic_coefficient,
            self.ld,
            self.bank,
            self.mu,
        )
    }
}

/// Why [`integrate_entry`] stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EndReason {
    /// The distance from the centre fell to the planet radius or below.
    Ground,
    /// The height rose above the top of the atmosphere with a positive flight path angle.
    LeftAtmosphere,
    /// `max_steps` steps were done.
    StepLimit,
}

/// The result of [`integrate_entry`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntryOutcome {
    /// Why the integration stopped.
    pub reason: EndReason,
    /// Number of steps done.
    pub steps: u32,
    /// Time of the end state, s.
    pub time: f64,
    /// State `(r, theta, V, g_a)` after the last step (not interpolated to the ground).
    pub state: [f64; 4],
    /// Number of rows written to the path buffer.
    pub stored: usize,
    /// Largest drag deceleration `rho V^2/(2 beta)` at a step point, m/s^2.
    pub peak_deceleration: f64,
    /// Height above the surface of that point, m.
    pub peak_deceleration_height: f64,
    /// Largest dynamic pressure `rho V^2/2` at a step point, Pa.
    pub peak_dynamic_pressure: f64,
    /// Height above the surface of that point, m.
    pub peak_dynamic_pressure_height: f64,
}

/// Integrates the planar entry with a fixed step of the Runge-Kutta method of order 4 (`e`-folded exponential
/// density `rho_0 exp(-h/H)`).
///
/// `start` is the state `(r, theta, V, g_a)` (see [`entry_rates`]), `step` the time step in s (above 0),
/// `max_steps` the step limit (at least 1), `top_height` the height in m above which a rising path has left the
/// atmosphere. The caller gives the buffer `path`: the rows `(t, r, theta, V, g_a)` of the start and of each
/// `store_every`-th step are written until the buffer is full (`store_every` at least 1). The peaks are
/// taken at the step points, so a small step is needed for a sharp peak; the error of a peak is of the order of
/// the step squared. Plain form only: for an uncertainty, sample the inputs. Derived (read: none; locator:
/// missing).
///
/// # Errors
/// `OutOfRange` for a model or an argument outside its range; `NotFinite` when the state is not finite.
///
/// ```
/// use ricemath_edl::entry::{integrate_entry, EndReason, EntryModel};
/// let model = EntryModel { mu: 3.986e14, planet_radius: 6.371e6, surface_density: 1.2, scale_height: 7200.0,
///     ballistic_coefficient: 300.0, ld: 0.0, bank: 0.0 };
/// let start = [6.371e6 + 120e3, 0.0, 7800.0, -0.05];
/// let mut path = [[0.0; 5]; 8];
/// let out = integrate_entry(&model, &start, 0.5, 10_000, 120e3, 1, &mut path).unwrap();
/// assert_eq!(out.reason, EndReason::Ground);
/// assert!(out.peak_deceleration > 0.0);
/// ```
#[expect(
    clippy::too_many_lines,
    reason = "one integration loop that keeps the order of the operations"
)]
pub fn integrate_entry(
    model: &EntryModel,
    start: &[f64; 4],
    step: f64,
    max_steps: u32,
    top_height: f64,
    store_every: u32,
    path: &mut [[f64; 5]],
) -> Result<EntryOutcome, Error> {
    model.validate()?;
    check(step, POSITIVE, "step")?;
    check(top_height, POSITIVE, "top_height")?;
    if max_steps == 0 {
        return Err(Error::OutOfRange {
            argument: "max_steps",
        });
    }
    if store_every == 0 {
        return Err(Error::OutOfRange {
            argument: "store_every",
        });
    }
    check(start[0], POSITIVE, "start")?;
    check(start[2], POSITIVE, "start")?;
    check(start[1], ANY, "start")?;
    check(start[3], ANY, "start")?;
    let big_r = model.planet_radius;
    let mut y = *start;
    let mut t = 0.0;
    let mut out = EntryOutcome {
        reason: EndReason::StepLimit,
        steps: 0,
        time: 0.0,
        state: y,
        stored: 0,
        peak_deceleration: 0.0,
        peak_deceleration_height: y[0] - big_r,
        peak_dynamic_pressure: 0.0,
        peak_dynamic_pressure_height: y[0] - big_r,
    };
    let record = |y: &[f64; 4], out: &mut EntryOutcome| {
        let rho = model.density(y[0]);
        let q = 0.5 * rho * y[2] * y[2];
        let a = q / model.ballistic_coefficient;
        if a > out.peak_deceleration {
            out.peak_deceleration = a;
            out.peak_deceleration_height = y[0] - big_r;
        }
        if q > out.peak_dynamic_pressure {
            out.peak_dynamic_pressure = q;
            out.peak_dynamic_pressure_height = y[0] - big_r;
        }
    };
    let store = |t: f64, y: &[f64; 4], out: &mut EntryOutcome, path: &mut [[f64; 5]]| {
        if out.stored < path.len() {
            path[out.stored] = [t, y[0], y[1], y[2], y[3]];
            out.stored += 1;
        }
    };
    record(&y, &mut out);
    store(t, &y, &mut out, path);
    for n in 1..=max_steps {
        let k1 = model.rates(&y);
        let k2 = model.rates(&axpy(&y, &k1, 0.5 * step));
        let k3 = model.rates(&axpy(&y, &k2, 0.5 * step));
        let k4 = model.rates(&axpy(&y, &k3, step));
        for i in 0..4 {
            y[i] += step / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        }
        t = f64::from(n) * step;
        for x in y {
            finite(x, "state")?;
        }
        out.steps = n;
        out.time = t;
        out.state = y;
        record(&y, &mut out);
        if n % store_every == 0 {
            store(t, &y, &mut out, path);
        }
        if y[0] <= big_r {
            out.reason = EndReason::Ground;
            break;
        }
        if y[0] - big_r > top_height && y[3] > 0.0 {
            out.reason = EndReason::LeftAtmosphere;
            break;
        }
        if y[2] <= 0.0 {
            return Err(Error::OutOfRange { argument: "start" });
        }
    }
    Ok(out)
}

fn axpy(y: &[f64; 4], k: &[f64; 4], h: f64) -> [f64; 4] {
    [
        y[0] + h * k[0],
        y[1] + h * k[1],
        y[2] + h * k[2],
        y[3] + h * k[3],
    ]
}

// ---------------------------------------------------------------------------------------------
// g. Corridor
// ---------------------------------------------------------------------------------------------

/// The limits of the entry corridor, flight path angles in rad (negative below the horizon).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corridor {
    /// The steepest angle whose peak deceleration stays at or below the limit.
    pub steepest: f64,
    /// The shallowest angle that does not leave the atmosphere again.
    pub shallowest: f64,
}

/// Settings of the numerical part of [`entry_corridor`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CorridorSearch {
    /// Entry speed at the top of the atmosphere, m/s.
    pub entry_speed: f64,
    /// Height of the top of the atmosphere, m: the entry starts here.
    pub top_height: f64,
    /// Time step of the integrator, s.
    pub step: f64,
    /// Step limit of each integration.
    pub max_steps: u32,
    /// Limit of the peak deceleration, m/s^2.
    pub deceleration_limit: f64,
    /// A flight path angle that stays below the limit, then one that is steeper and exceeds it.
    pub steep_bracket: (f64, f64),
    /// An angle that leaves the atmosphere, then one that is steeper and does not.
    pub shallow_bracket: (f64, f64),
    /// Width of the bracket, rad, at which each bisection stops (above 0).
    pub tolerance: f64,
}

fn bisect(
    mut a: f64,
    mut b: f64,
    tol: f64,
    mut pred: impl FnMut(f64) -> Result<bool, Error>,
) -> Result<f64, Error> {
    // pred(a) is false and pred(b) is true; the result is the false side.
    let mut n = 0;
    while (a - b).abs() > tol && n < 200 {
        let m = a.midpoint(b);
        if pred(m)? {
            b = m;
        } else {
            a = m;
        }
        n += 1;
    }
    Ok(a)
}

/// The entry corridor by bisection on [`integrate_entry`] (numeric, derived; read: none; locator: missing).
///
/// The steep limit is the steepest angle whose peak deceleration is at most `deceleration_limit`; the shallow
/// limit is the shallowest angle for which the path does not leave the atmosphere again. Each is found by
/// bisection between two angles of the caller until the bracket is narrower than `tolerance` (rad); the
/// returned angles lie on the safe side of the last bracket, so each is within `tolerance` of the limit of
/// the integrator. Plain form only.
///
/// # Errors
/// `OutOfRange` named `steep_bracket` or `shallow_bracket` when the two angles do not bracket the limit,
/// `deceleration_limit` when the steepest angle is shallower than the shallowest (no corridor), or the error of
/// [`integrate_entry`].
///
/// ```
/// use ricemath_edl::entry::{entry_corridor, CorridorSearch, EntryModel};
/// let model = EntryModel { mu: 3.986e14, planet_radius: 6.371e6, surface_density: 1.2, scale_height: 7200.0,
///     ballistic_coefficient: 300.0, ld: 0.3, bank: 0.0 };
/// let search = CorridorSearch { entry_speed: 7800.0, top_height: 120e3, step: 0.5, max_steps: 20_000,
///     deceleration_limit: 100.0, steep_bracket: (-0.05, -0.5), shallow_bracket: (-0.0001, -0.05),
///     tolerance: 1e-3 };
/// let c = entry_corridor(&model, &search);
/// assert!(c.is_err() || c.unwrap().steepest <= 0.0);
/// ```
pub fn entry_corridor(model: &EntryModel, search: &CorridorSearch) -> Result<Corridor, Error> {
    check(search.tolerance, POSITIVE, "tolerance")?;
    check(search.deceleration_limit, POSITIVE, "deceleration_limit")?;
    check(search.entry_speed, POSITIVE, "entry_speed")?;
    for a in [search.steep_bracket.0, search.steep_bracket.1] {
        check(a, ENTRY_ANGLE, "steep_bracket")?;
    }
    for a in [search.shallow_bracket.0, search.shallow_bracket.1] {
        check(a, ENTRY_ANGLE, "shallow_bracket")?;
    }
    let run = |angle: f64| -> Result<EntryOutcome, Error> {
        let start = [
            model.planet_radius + search.top_height,
            0.0,
            search.entry_speed,
            angle,
        ];
        integrate_entry(
            model,
            &start,
            search.step,
            search.max_steps,
            search.top_height,
            1,
            &mut [],
        )
    };
    let exceeds = |angle: f64| -> Result<bool, Error> {
        Ok(run(angle)?.peak_deceleration > search.deceleration_limit)
    };
    let skips =
        |angle: f64| -> Result<bool, Error> { Ok(run(angle)?.reason == EndReason::LeftAtmosphere) };
    let (s0, s1) = search.steep_bracket;
    if s1 >= s0 || exceeds(s0)? || !exceeds(s1)? {
        return Err(Error::OutOfRange {
            argument: "steep_bracket",
        });
    }
    let (h0, h1) = search.shallow_bracket;
    if h1 >= h0 || !skips(h0)? || skips(h1)? {
        return Err(Error::OutOfRange {
            argument: "shallow_bracket",
        });
    }
    let steepest = bisect(s0, s1, search.tolerance, exceeds)?;
    // The shallow search looks for the transition from "skips" (true) to "stays" (false): flip the sense.
    let shallowest = bisect(h1, h0, search.tolerance, skips)?;
    if shallowest < steepest {
        return Err(Error::OutOfRange {
            argument: "deceleration_limit",
        });
    }
    Ok(Corridor {
        steepest,
        shallowest,
    })
}

#[cfg(test)]
mod uncertainty_overflow_tests {
    use super::{Interval, propagate};

    #[test]
    fn overflow_and_zero_deviation_keep_nonzero_uncertainty() {
        let ranges = [Interval {
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
            lo_closed: false,
            hi_closed: false,
        }; 2];
        let names = ["first", "second"];
        let zero_deviation = propagate(
            0.0,
            [1.0e200, 1.0],
            &[1.0, 1.0],
            &[0.0, 1.0],
            None,
            &ranges,
            &names,
            0.0,
        )
        .unwrap();
        assert_eq!(zero_deviation.output.std_dev, 1.0);
        let correlation = [[1.0, -0.5], [-0.5, 1.0]];
        let cancellation = propagate(
            0.0,
            [1.0e200, 1.0e200],
            &[1.0, 1.0],
            &[1.0, 1.0],
            Some(&correlation),
            &ranges,
            &names,
            0.0,
        )
        .unwrap();
        assert!((cancellation.output.std_dev / 1.0e200 - 1.0).abs() < 1.0e-15);
        let ordinary = propagate(
            0.0,
            [3.0, 4.0],
            &[1.0, 1.0],
            &[1.0, 1.0],
            None,
            &ranges,
            &names,
            0.0,
        )
        .unwrap();
        assert_eq!(ordinary.output.std_dev, 5.0);
    }
}
