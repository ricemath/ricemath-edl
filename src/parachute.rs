//! Parachute descent rate, size, filling time, opening load, deployment limits and wind drift.
//!
//! Units are SI. All relations are derived again from the definitions in the doc of each function. Citation of
//! the methods (terminal descent rate from the balance of weight and drag, the fill constant `n` as the
//! definition of the filling time, the opening load as `q CdS C_x X_1`, drift as the sum of wind times time in
//! each layer): derived from the definition; read: none; locator: missing. The book of Knacke (NWC TP 6575) is the
//! usual reference for the canopy numbers; read: none; locator: missing.
//!
//! The fill constant `n`, the opening load factor `C_x` and the load reduction factor `X_1` depend on the canopy
//! and have no default. A user finds them in the data of the maker, in drop tests or in a handbook such as the
//! one of Knacke. [`opening_load`] needs `0 < X_1 <= 1`.
//!
//! Each function has the forms of `spec/uncertainty.md` section 2: `name`, `name_with` when it uses a setting,
//! `name_u` and `name_propagate`. [`wind_drift`] has a `_u` form for slices; [`landing_ellipse`] and
//! [`within_deployment_limits`] have the plain form only (a matrix or a flag has no gradient here).
//!
//! Left out: the opening ballistic parameter (no document that was read prints a definition) and a shipped
//! record of tested deployment limits (see `docs/expansion/parachute-and-descent-rs.md`).
//!
//! Setting used: `standard_gravity` (only [`opening_load_g`]).
#![expect(
    clippy::indexing_slicing,
    reason = "fixed-size arrays are indexed by constant or loop-bounded positions"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::struct_excessive_bools,
    clippy::manual_midpoint,
    reason = "names follow the symbols of the formulas; the record mirrors the flags of the settings; the form of the formula is kept for the same bits"
)]

use crate::entry::{Interval, POSITIVE, check, finite, propagate};
use crate::error::Error;
use crate::settings::Settings;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::PI;

/// From 0 (not included) to 1 (included).
const UNIT_HALF_OPEN: Interval = Interval {
    lo: 0.0,
    hi: 1.0,
    lo_closed: false,
    hi_closed: true,
};
const ANY: Interval = Interval {
    lo: f64::NEG_INFINITY,
    hi: f64::INFINITY,
    lo_closed: false,
    hi_closed: false,
};

/// The `_u` and `_propagate` forms of a function without settings.
macro_rules! forms {
    ($plain:ident, $u:ident, $prop:ident, $core:ident, $n:literal, [$($a:ident),+], $names:expr, $ranges:expr) => {
        #[doc = concat!("The form of [`", stringify!($plain), "`] with one [`Measured`] for each input, in the same order.\n\n# Errors\n`UncertainError::Plain` as the plain call; `BadStdDev` for a bad standard deviation; `Unavailable` when a derivative is not finite.")]
        pub fn $u($($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            let values = [$($a.value()),+];
            let std_devs = [$($a.std_dev()),+];
            Ok($prop(&values, &std_devs, None)?.output)
        }

        #[doc = concat!("The low-level form of [`", stringify!($plain), "`]: correlated inputs and the full gradient.\n\n# Errors\nAs the `_u` form; `BadCorrelation` for a correlation matrix that is not valid.")]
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
// a. Descent rate, drag area, diameter
// ---------------------------------------------------------------------------------------------

fn dr_core(v: &[f64; 4]) -> Result<(f64, [f64; 4]), Error> {
    let [m, g, rho, cds] = *v;
    check(m, POSITIVE, "mass")?;
    check(g, POSITIVE, "gravity")?;
    check(rho, POSITIVE, "density")?;
    check(cds, POSITIVE, "drag_area")?;
    let r = finite(libm::sqrt(2.0 * m * g / (rho * cds)), "mass")?;
    Ok((
        r,
        [
            r / (2.0 * m),
            r / (2.0 * g),
            -r / (2.0 * rho),
            -r / (2.0 * cds),
        ],
    ))
}

/// Steady descent rate `v = sqrt(2 m g / (rho CdS))` in m/s (weight equals drag; derived).
///
/// `mass` in kg, `gravity` in m/s^2, `density` in kg/m^3 and `drag_area` (`CdS`) in m^2; each above 0.
///
/// # Errors
/// `OutOfRange` for an argument that is not above 0 or not finite; `NotFinite` for an overflow.
///
/// ```
/// let v = ricemath_edl::parachute::descent_rate(100.0, 9.80665, 1.225, 40.0).unwrap();
/// assert!((v - 6.3267007877).abs() < 1e-9);
/// ```
pub fn descent_rate(mass: f64, gravity: f64, density: f64, drag_area: f64) -> Result<f64, Error> {
    Ok(dr_core(&[mass, gravity, density, drag_area])?.0)
}

forms!(
    descent_rate,
    descent_rate_u,
    descent_rate_propagate,
    dr_core,
    4,
    [mass, gravity, density, drag_area],
    ["mass", "gravity", "density", "drag_area"],
    [POSITIVE, POSITIVE, POSITIVE, POSITIVE]
);

fn da_core(v: &[f64; 4]) -> Result<(f64, [f64; 4]), Error> {
    let [m, g, rho, r] = *v;
    check(m, POSITIVE, "mass")?;
    check(g, POSITIVE, "gravity")?;
    check(rho, POSITIVE, "density")?;
    check(r, POSITIVE, "rate")?;
    let a = finite(2.0 * m * g / (rho * r * r), "mass")?;
    Ok((a, [a / m, a / g, -a / rho, -2.0 * a / r]))
}

/// Drag area `CdS = 2 m g / (rho v^2)` in m^2 for a descent rate (derived; the inverse of [`descent_rate`]).
///
/// `mass` in kg, `gravity` in m/s^2, `density` in kg/m^3 and `rate` in m/s; each above 0.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let a = ricemath_edl::parachute::drag_area_for_rate(100.0, 9.80665, 1.225, 6.3267007877).unwrap();
/// assert!((a - 40.0).abs() < 1e-6);
/// ```
pub fn drag_area_for_rate(mass: f64, gravity: f64, density: f64, rate: f64) -> Result<f64, Error> {
    Ok(da_core(&[mass, gravity, density, rate])?.0)
}

forms!(
    drag_area_for_rate,
    drag_area_for_rate_u,
    drag_area_for_rate_propagate,
    da_core,
    4,
    [mass, gravity, density, rate],
    ["mass", "gravity", "density", "rate"],
    [POSITIVE, POSITIVE, POSITIVE, POSITIVE]
);

fn cd_core(v: &[f64; 2]) -> Result<(f64, [f64; 2]), Error> {
    let [cds, cd] = *v;
    check(cds, POSITIVE, "drag_area")?;
    check(cd, POSITIVE, "drag_coefficient")?;
    let d = finite(libm::sqrt(4.0 * cds / (PI * cd)), "drag_area")?;
    Ok((d, [d / (2.0 * cds), -d / (2.0 * cd)]))
}

/// Nominal diameter `D = sqrt(4 CdS / (pi Cd))` in m of a canopy with the drag area `CdS` and the drag coefficient
/// `Cd` (derived: `S = pi D^2 / 4`).
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let d = ricemath_edl::parachute::canopy_diameter(40.0, 0.8).unwrap();
/// assert!((d - 7.9788456).abs() < 1e-6);
/// ```
pub fn canopy_diameter(drag_area: f64, drag_coefficient: f64) -> Result<f64, Error> {
    Ok(cd_core(&[drag_area, drag_coefficient])?.0)
}

forms!(
    canopy_diameter,
    canopy_diameter_u,
    canopy_diameter_propagate,
    cd_core,
    2,
    [drag_area, drag_coefficient],
    ["drag_area", "drag_coefficient"],
    [POSITIVE, POSITIVE]
);

// ---------------------------------------------------------------------------------------------
// b. Filling time
// ---------------------------------------------------------------------------------------------

fn ft_core(v: &[f64; 3]) -> Result<(f64, [f64; 3]), Error> {
    let [n, d0, speed] = *v;
    check(n, POSITIVE, "fill_constant")?;
    check(d0, POSITIVE, "nominal_diameter")?;
    check(speed, POSITIVE, "speed")?;
    let t = finite(n * d0 / speed, "fill_constant")?;
    Ok((t, [t / n, t / d0, -t / speed]))
}

/// Filling time `t_f = n D_0 / V` in s: the definition of the fill constant `n`.
///
/// `n` depends on the canopy and has no default. Take it from the data of the maker, from drop tests or from
/// a handbook such as Knacke (NWC TP 6575). `nominal_diameter` in m, `speed` in m/s at the start of filling.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let t = ricemath_edl::parachute::filling_time(8.0, 10.0, 40.0).unwrap();
/// assert_eq!(t, 2.0);
/// ```
pub fn filling_time(fill_constant: f64, nominal_diameter: f64, speed: f64) -> Result<f64, Error> {
    Ok(ft_core(&[fill_constant, nominal_diameter, speed])?.0)
}

forms!(
    filling_time,
    filling_time_u,
    filling_time_propagate,
    ft_core,
    3,
    [fill_constant, nominal_diameter, speed],
    ["fill_constant", "nominal_diameter", "speed"],
    [POSITIVE, POSITIVE, POSITIVE]
);

// ---------------------------------------------------------------------------------------------
// c. Opening load
// ---------------------------------------------------------------------------------------------

fn ol_core(v: &[f64; 4]) -> Result<(f64, [f64; 4]), Error> {
    let [q, cds, cx, x1] = *v;
    check(q, POSITIVE, "dynamic_pressure")?;
    check(cds, POSITIVE, "drag_area")?;
    check(cx, POSITIVE, "opening_load_factor")?;
    check(x1, UNIT_HALF_OPEN, "load_reduction_factor")?;
    let f = finite(q * cds * cx * x1, "dynamic_pressure")?;
    Ok((f, [f / q, f / cds, f / cx, f / x1]))
}

/// Opening load `F = q CdS C_x X_1` in N (derived from the definition of the opening load factor).
///
/// `dynamic_pressure` in Pa, `drag_area` in m^2, `opening_load_factor` `C_x` (above 0) and
/// `load_reduction_factor` `X_1` (above 0, up to and including 1). `C_x` and `X_1` have no default.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let f = ricemath_edl::parachute::opening_load(2000.0, 40.0, 1.5, 0.5).unwrap();
/// assert_eq!(f, 60000.0);
/// ```
pub fn opening_load(
    dynamic_pressure: f64,
    drag_area: f64,
    opening_load_factor: f64,
    load_reduction_factor: f64,
) -> Result<f64, Error> {
    Ok(ol_core(&[
        dynamic_pressure,
        drag_area,
        opening_load_factor,
        load_reduction_factor,
    ])?
    .0)
}

forms!(
    opening_load,
    opening_load_u,
    opening_load_propagate,
    ol_core,
    4,
    [
        dynamic_pressure,
        drag_area,
        opening_load_factor,
        load_reduction_factor
    ],
    [
        "dynamic_pressure",
        "drag_area",
        "opening_load_factor",
        "load_reduction_factor"
    ],
    [POSITIVE, POSITIVE, POSITIVE, UNIT_HALF_OPEN]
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

fn olg_core(v: &[f64; 5]) -> Result<(f64, [f64; 5]), Error> {
    let [q, cds, cx, x1, mass] = *v;
    check(mass, POSITIVE, "mass")?;
    let (f, g) = ol_core(&[q, cds, cx, x1])?;
    let a = f / mass;
    Ok((
        a,
        [
            g[0] / mass,
            g[1] / mass,
            g[2] / mass,
            g[3] / mass,
            -a / mass,
        ],
    ))
}

/// Opening load in g, `q CdS C_x X_1 / (m g_0)`, with the default settings (`standard_gravity`).
///
/// # Errors
/// As [`opening_load`]; `OutOfRange` for a `mass` that is not above 0.
///
/// ```
/// let g = ricemath_edl::parachute::opening_load_g(2000.0, 40.0, 1.5, 0.5, 100.0).unwrap();
/// assert!((g - 61.18).abs() < 0.01);
/// ```
pub fn opening_load_g(
    dynamic_pressure: f64,
    drag_area: f64,
    opening_load_factor: f64,
    load_reduction_factor: f64,
    mass: f64,
) -> Result<f64, Error> {
    opening_load_g_with(
        &Settings::DEFAULT,
        dynamic_pressure,
        drag_area,
        opening_load_factor,
        load_reduction_factor,
        mass,
    )
}

/// As [`opening_load_g`] with the settings of the caller.
///
/// # Errors
/// As [`opening_load_g`]; `BadSetting` when `standard_gravity` is not valid.
///
/// ```
/// use ricemath_edl::{Settings, parachute::opening_load_g_with};
/// let g = opening_load_g_with(&Settings::DEFAULT, 2000.0, 40.0, 1.5, 0.5, 100.0).unwrap();
/// assert!(g > 0.0);
/// ```
pub fn opening_load_g_with(
    settings: &Settings,
    dynamic_pressure: f64,
    drag_area: f64,
    opening_load_factor: f64,
    load_reduction_factor: f64,
    mass: f64,
) -> Result<f64, Error> {
    let g0 = gravity(settings)?.value();
    let v = [
        dynamic_pressure,
        drag_area,
        opening_load_factor,
        load_reduction_factor,
        mass,
    ];
    Ok(olg_core(&v)?.0 / g0)
}

/// The form of [`opening_load_g`] with one [`Measured`] for each input.
///
/// # Errors
/// As the plain call; `BadStdDev`.
///
/// ```
/// use ricemath_edl::{Measured, Settings, parachute::opening_load_g_u};
/// let r = opening_load_g_u(&Settings::DEFAULT, Measured::new(2000.0, 100.0).unwrap(),
///     Measured::exact(40.0), Measured::new(1.5, 0.1).unwrap(), Measured::exact(0.5),
///     Measured::exact(100.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
pub fn opening_load_g_u(
    settings: &Settings,
    dynamic_pressure: Measured<f64>,
    drag_area: Measured<f64>,
    opening_load_factor: Measured<f64>,
    load_reduction_factor: Measured<f64>,
    mass: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let all = [
        dynamic_pressure,
        drag_area,
        opening_load_factor,
        load_reduction_factor,
        mass,
    ];
    let values = all.map(|m| m.value());
    let std_devs = all.map(|m| m.std_dev());
    Ok(opening_load_g_propagate(settings, &values, &std_devs, None)?.output)
}

/// The low-level form of [`opening_load_g`]; the standard deviation of `standard_gravity` adds its part.
///
/// # Errors
/// As [`opening_load_g_u`]; `BadCorrelation`.
///
/// ```
/// use ricemath_edl::{Settings, parachute::opening_load_g_propagate};
/// let p = opening_load_g_propagate(&Settings::DEFAULT, &[2000.0, 40.0, 1.5, 0.5, 100.0], &[0.0; 5], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
pub fn opening_load_g_propagate(
    settings: &Settings,
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let g0 = gravity(settings)?;
    let (f, grad) = olg_core(values)?;
    let value = f / g0.value();
    let gradient = grad.map(|x| x / g0.value());
    let part = value / g0.value() * g0.std_dev();
    propagate(
        value,
        gradient,
        values,
        std_devs,
        correlation,
        &[POSITIVE, POSITIVE, POSITIVE, UNIT_HALF_OPEN, POSITIVE],
        &[
            "dynamic_pressure",
            "drag_area",
            "opening_load_factor",
            "load_reduction_factor",
            "mass",
        ],
        part * part,
    )
}

// ---------------------------------------------------------------------------------------------
// e. Deployment limits
// ---------------------------------------------------------------------------------------------

/// A record of limits of the caller: a Mach range and a dynamic pressure range (Pa). Both ends are included.
///
/// The library ships no record of this kind: a tested range is not a permission to fly.
///
/// ```
/// let l = ricemath_edl::parachute::DeploymentLimits { mach_min: 0.5, mach_max: 2.2, dynamic_pressure_min: 300.0, dynamic_pressure_max: 800.0 };
/// assert!(l.mach_min < l.mach_max);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeploymentLimits {
    /// Lowest Mach number.
    pub mach_min: f64,
    /// Highest Mach number.
    pub mach_max: f64,
    /// Lowest dynamic pressure in Pa.
    pub dynamic_pressure_min: f64,
    /// Highest dynamic pressure in Pa.
    pub dynamic_pressure_max: f64,
}

/// The answer of [`within_deployment_limits`]: each field is true when that limit is passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitCheck {
    /// The Mach number is not below `mach_min`.
    pub mach_min: bool,
    /// The Mach number is not above `mach_max`.
    pub mach_max: bool,
    /// The dynamic pressure is not below `dynamic_pressure_min`.
    pub dynamic_pressure_min: bool,
    /// The dynamic pressure is not above `dynamic_pressure_max`.
    pub dynamic_pressure_max: bool,
}

impl LimitCheck {
    /// True when all four limits are passed.
    #[must_use]
    pub fn all(&self) -> bool {
        self.mach_min && self.mach_max && self.dynamic_pressure_min && self.dynamic_pressure_max
    }
}

/// Compare a Mach number and a dynamic pressure with the limits of the caller; each limit is named in the answer.
///
/// # Errors
/// `OutOfRange` when `mach` or `dynamic_pressure` is below 0 or not finite, or a limit is not finite, below 0 or
/// has its minimum above its maximum.
///
/// ```
/// use ricemath_edl::parachute::{DeploymentLimits, within_deployment_limits};
/// let l = DeploymentLimits { mach_min: 0.5, mach_max: 2.2, dynamic_pressure_min: 300.0, dynamic_pressure_max: 800.0 };
/// let c = within_deployment_limits(2.5, 500.0, &l).unwrap();
/// assert!(!c.mach_max && c.mach_min && c.dynamic_pressure_min && c.dynamic_pressure_max);
/// ```
pub fn within_deployment_limits(
    mach: f64,
    dynamic_pressure: f64,
    limits: &DeploymentLimits,
) -> Result<LimitCheck, Error> {
    check(mach, crate::entry::NON_NEGATIVE, "mach")?;
    check(
        dynamic_pressure,
        crate::entry::NON_NEGATIVE,
        "dynamic_pressure",
    )?;
    check(limits.mach_min, crate::entry::NON_NEGATIVE, "limits")?;
    check(limits.mach_max, crate::entry::NON_NEGATIVE, "limits")?;
    check(
        limits.dynamic_pressure_min,
        crate::entry::NON_NEGATIVE,
        "limits",
    )?;
    check(
        limits.dynamic_pressure_max,
        crate::entry::NON_NEGATIVE,
        "limits",
    )?;
    if limits.mach_min > limits.mach_max
        || limits.dynamic_pressure_min > limits.dynamic_pressure_max
    {
        return Err(Error::OutOfRange { argument: "limits" });
    }
    Ok(LimitCheck {
        mach_min: mach >= limits.mach_min,
        mach_max: mach <= limits.mach_max,
        dynamic_pressure_min: dynamic_pressure >= limits.dynamic_pressure_min,
        dynamic_pressure_max: dynamic_pressure <= limits.dynamic_pressure_max,
    })
}

// ---------------------------------------------------------------------------------------------
// f. Wind drift and landing ellipse
// ---------------------------------------------------------------------------------------------

/// The drift over layers: east and north displacement in m and the descent time in s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindDrift {
    /// Drift to the east in m.
    pub east: f64,
    /// Drift to the north in m.
    pub north: f64,
    /// Descent time in s.
    pub time: f64,
}

/// The result of [`wind_drift_u`]: the drift, the 2 by 2 covariance (east, north) in m^2 and the standard deviation of the time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindDriftU {
    /// Drift and descent time.
    pub drift: WindDrift,
    /// Covariance of (east, north) in m^2.
    pub covariance: [[f64; 2]; 2],
    /// Standard deviation of the descent time in s.
    pub time_std_dev: f64,
}

fn drift_check(h: &[f64], v: &[f64], e: &[f64], n: &[f64]) -> Result<(), Error> {
    if h.is_empty() || h.len() != v.len() || h.len() != e.len() || h.len() != n.len() {
        return Err(Error::OutOfRange { argument: "layers" });
    }
    for i in 0..h.len() {
        check(h[i], POSITIVE, "layer_heights")?;
        check(v[i], POSITIVE, "descent_rates")?;
        check(e[i], ANY, "wind_east")?;
        check(n[i], ANY, "wind_north")?;
    }
    Ok(())
}

/// Drift of a parachute through layers: `sum u_i dz_i / v_i` to the east and to the north, and the time
/// `sum dz_i / v_i` (derived).
///
/// `layer_heights` are the thicknesses `dz_i` in m (above 0), `descent_rates` in m/s (above 0) and the winds
/// in m/s (wind blowing toward east or north is positive). The four slices have the same length of at least 1.
///
/// # Errors
/// `OutOfRange` for a slice of another length, an empty slice or a value outside its range; `NotFinite`.
///
/// ```
/// let d = ricemath_edl::parachute::wind_drift(&[1000.0, 1000.0], &[5.0, 5.0], &[10.0, 10.0], &[0.0, 0.0]).unwrap();
/// assert_eq!(d.east, 4000.0);
/// assert_eq!(d.time, 400.0);
/// ```
pub fn wind_drift(
    layer_heights: &[f64],
    descent_rates: &[f64],
    wind_east: &[f64],
    wind_north: &[f64],
) -> Result<WindDrift, Error> {
    drift_check(layer_heights, descent_rates, wind_east, wind_north)?;
    let (mut e, mut n, mut t) = (0.0, 0.0, 0.0);
    for i in 0..layer_heights.len() {
        let dt = layer_heights[i] / descent_rates[i];
        e += wind_east[i] * dt;
        n += wind_north[i] * dt;
        t += dt;
    }
    Ok(WindDrift {
        east: finite(e, "wind_east")?,
        north: finite(n, "wind_north")?,
        time: finite(t, "layer_heights")?,
    })
}

/// The form of [`wind_drift`] with a standard deviation for each wind and each rate; the layers are independent,
/// the east and north winds are independent, the thicknesses are exact. The east and north drift share the
/// descent rates, so their covariance is `sum u_i w_i dz_i^2 sd(v_i)^2 / v_i^4`.
///
/// # Errors
/// As [`wind_drift`]; `BadStdDev` for a standard deviation that is not finite or is below 0.
///
/// ```
/// use ricemath_edl::parachute::wind_drift_u;
/// let r = wind_drift_u(&[1000.0], &[5.0], &[0.0], &[10.0], &[1.0], &[1.0], &[0.0]).unwrap();
/// assert_eq!(r.covariance[0][0], 40000.0);
/// ```
pub fn wind_drift_u(
    layer_heights: &[f64],
    descent_rates: &[f64],
    wind_east: &[f64],
    wind_north: &[f64],
    wind_east_sd: &[f64],
    wind_north_sd: &[f64],
    descent_rates_sd: &[f64],
) -> Result<WindDriftU, UncertainError> {
    let len = layer_heights.len();
    if wind_east_sd.len() != len || wind_north_sd.len() != len || descent_rates_sd.len() != len {
        return Err(UncertainError::Plain(Error::OutOfRange {
            argument: "layers",
        }));
    }
    let drift = wind_drift(layer_heights, descent_rates, wind_east, wind_north)?;
    let bad = |s: &[f64], name: &'static str| -> Result<(), UncertainError> {
        for x in s {
            if !(x.is_finite() && *x >= 0.0) {
                return Err(UncertainError::BadStdDev { input: name });
            }
        }
        Ok(())
    };
    bad(wind_east_sd, "wind_east")?;
    bad(wind_north_sd, "wind_north")?;
    bad(descent_rates_sd, "descent_rates")?;
    let (mut cee, mut cnn, mut cen, mut vt) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..len {
        let dz = layer_heights[i];
        let v = descent_rates[i];
        let a = dz / v;
        let b = dz / (v * v);
        let sv2 = descent_rates_sd[i] * descent_rates_sd[i];
        cee +=
            a * a * wind_east_sd[i] * wind_east_sd[i] + wind_east[i] * wind_east[i] * b * b * sv2;
        cnn += a * a * wind_north_sd[i] * wind_north_sd[i]
            + wind_north[i] * wind_north[i] * b * b * sv2;
        cen += wind_east[i] * wind_north[i] * b * b * sv2;
        vt += b * b * sv2;
    }
    Ok(WindDriftU {
        drift,
        covariance: [[cee, cen], [cen, cnn]],
        time_std_dev: libm::sqrt(vt),
    })
}

// exact-ok-begin: relative tolerance of the symmetry and semidefinite check
const SYMMETRY_TOLERANCE: f64 = 1e-9;
// exact-ok-end

/// The landing ellipse: half axes in m, the angle of the major axis and the share inside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandingEllipse {
    /// Major half axis in m.
    pub major: f64,
    /// Minor half axis in m.
    pub minor: f64,
    /// Angle of the major axis from east toward north in rad, from -pi/2 (not included) to pi/2 (included).
    pub angle: f64,
    /// Share of a normal distribution inside the ellipse, `1 - exp(-k^2/2)`.
    pub share_inside: f64,
}

/// Half axes, angle and probability of the ellipse of `k` standard deviations of a 2 by 2 covariance (derived
/// from the eigenvalues of the matrix).
///
/// # Errors
/// `OutOfRange` for a `k` that is not above 0, a matrix that is not finite, not symmetric or not positive
/// semidefinite.
///
/// ```
/// let e = ricemath_edl::parachute::landing_ellipse(&[[4.0, 0.0], [0.0, 1.0]], 1.0).unwrap();
/// assert_eq!((e.major, e.minor), (2.0, 1.0));
/// assert!((e.share_inside - 0.3934693403).abs() < 1e-10);
/// ```
pub fn landing_ellipse(covariance: &[[f64; 2]; 2], k: f64) -> Result<LandingEllipse, Error> {
    check(k, POSITIVE, "k")?;
    let [[a, b], [c, d]] = *covariance;
    for x in [a, b, c, d] {
        check(x, ANY, "covariance")?;
    }
    let scale = a.abs().max(d.abs()).max(b.abs());
    if (b - c).abs() > SYMMETRY_TOLERANCE * scale
        || a < 0.0
        || d < 0.0
        || a * d - b * c < -SYMMETRY_TOLERANCE * scale * scale
    {
        return Err(Error::OutOfRange {
            argument: "covariance",
        });
    }
    let mid = (a + d) / 2.0;
    let rad = libm::hypot((a - d) / 2.0, b);
    let l1 = mid + rad;
    let l2 = (mid - rad).max(0.0);
    let angle = libm::atan2(2.0 * b, a - d) / 2.0;
    Ok(LandingEllipse {
        major: k * libm::sqrt(l1),
        minor: k * libm::sqrt(l2),
        angle,
        share_inside: finite(1.0 - libm::exp(-k * k / 2.0), "k")?,
    })
}
