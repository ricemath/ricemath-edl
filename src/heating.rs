//! Stagnation-point heating, wall temperature and first heat shield estimates.
//!
//! Units are SI (m, kg, s, Pa, W/m^2, J/kg, K). The relations are for one point (the stagnation point), a cold
//! wall and gas in equilibrium. They give a first estimate and are no design of a heat shield.
//!
//! Calibration sets (the coefficients of a relation with their source) are arguments of the functions that use
//! them; they have no field in [`Settings`]. Each set has its lines in
//! `spec/calibrations/shipped.tsv`. A set has standard deviation 0 for each number that its source prints
//! without one, and `scatter` 0 (the sources give no scatter in dex).
//!
//! Forms: the plain call uses the default set where the signature has no set. A function with a set has the
//! forms `name_with` (the set is the first argument), `name_u` and `name_propagate`.
//! Citation of the derived forms (radiative equilibrium temperature, ablated mass, recession depth): derived
//! from the definition; read: none; locator: missing.
#![expect(
    clippy::too_many_arguments,
    clippy::unreadable_literal,
    clippy::doc_markdown,
    reason = "formulas take one argument for each physical quantity; literals are written as generated; names of symbols in the docs are not code"
)]

use crate::entry::{Interval, NON_NEGATIVE, POSITIVE, check, finite, propagate};
use crate::error::Error;
use crate::exact::ratio;
use crate::settings::Settings;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

/// One standard atmosphere in pascal (exact; used by NASA TR R-376 for `p_s` in atm).
const ATM: f64 = ratio(101325, 1);

// exact-ok-begin: tolerance of the fraction sum
const SUM_TOLERANCE: f64 = 1e-9;
// exact-ok-end
/// A step of the value at the seam of at most this fraction of the standard deviation is not a step.
const STEP_FRACTION: f64 = ratio(1, 100);

const fn m0(value: f64) -> Measured<f64> {
    Measured::known(value, 0.0)
}

fn sq(x: f64) -> f64 {
    x * x
}

// ---------------------------------------------------------------------------------------------
// Calibration sets
// ---------------------------------------------------------------------------------------------

/// Which form the coefficient of a [`ConvectiveSet`] has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvectiveForm {
    /// `k` of `q = k sqrt(rho/R_n) V^3`, in SI units (W m^-2 for rho in kg/m^3, R_n in m, V in m/s).
    Direct,
    /// `K` of `q = K sqrt(p_s/R_n) (h_s - h_w)` with `p_s` in atm: kg s^-1 m^(-3/2) atm^(-1/2).
    Enthalpy,
}

/// The coefficient of a convective heating relation for one gas or gas mixture.
///
/// A set of the form `Enthalpy` gives `k = K / (2 sqrt(101325))` for the form with the speed: with
/// `p_s = rho V^2`, `h_s = V^2/2`, `h_w = 0` and 1 atm = 101325 Pa. This step is an approximation.
///
/// ```
/// let k = ricemath_edl::heating::TR_R376_AIR.k();
/// assert!((k.value() / 1.7483e-4 - 1.0).abs() < 1e-3);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConvectiveSet {
    /// Key of the set.
    pub key: &'static str,
    /// Citation of the set.
    pub citation: &'static str,
    /// Form of the coefficient.
    pub form: ConvectiveForm,
    /// The coefficient as the source prints it.
    pub coefficient: Measured<f64>,
}

impl ConvectiveSet {
    /// A set of the form `Enthalpy` (for example a mixture from [`mixture_coefficient`]).
    ///
    /// ```
    /// use ricemath_edl::{Measured, heating::ConvectiveSet};
    /// let s = ConvectiveSet::enthalpy("mine", Measured::exact(0.11));
    /// assert!(s.k().value() > 0.0);
    /// ```
    #[must_use]
    pub const fn enthalpy(key: &'static str, coefficient: Measured<f64>) -> Self {
        Self {
            key,
            citation: "caller",
            form: ConvectiveForm::Enthalpy,
            coefficient,
        }
    }

    /// The coefficient `k` of the form with the speed, in SI units, with its standard deviation.
    #[must_use]
    pub fn k(&self) -> Measured<f64> {
        match self.form {
            ConvectiveForm::Direct => self.coefficient,
            ConvectiveForm::Enthalpy => {
                let d = 2.0 * libm::sqrt(ATM);
                Measured::known(self.coefficient.value() / d, self.coefficient.std_dev() / d)
            }
        }
    }
}

macro_rules! base_gas {
    ($name:ident, $key:literal, $k:literal, $text:literal) => {
        #[doc = concat!("NASA TR R-376 Table II, ", $text, ": `K` for a cold wall in equilibrium gas (key `", $key, "`).")]
        pub const $name: ConvectiveSet = ConvectiveSet {
            key: $key,
            citation: "Sutton and Graves 1971, NASA TR R-376, Table II; read: direct",
            form: ConvectiveForm::Enthalpy,
            coefficient: m0($k),
        };
    };
}

base_gas!(TR_R376_N2, "tr_r376_n2", 0.1112, "N2");
base_gas!(TR_R376_O2, "tr_r376_o2", 0.1201, "O2");
base_gas!(TR_R376_H2, "tr_r376_h2", 0.0395, "H2");
base_gas!(TR_R376_HE, "tr_r376_he", 0.0797, "He");
base_gas!(TR_R376_NE, "tr_r376_ne", 0.1474, "Ne");
base_gas!(TR_R376_AR, "tr_r376_ar", 0.1495, "Ar");
base_gas!(TR_R376_CO2, "tr_r376_co2", 0.1210, "CO2");
base_gas!(TR_R376_NH3, "tr_r376_nh3", 0.0990, "NH3");
base_gas!(TR_R376_CH4, "tr_r376_ch4", 0.0807, "CH4");
base_gas!(
    TR_R376_AIR,
    "tr_r376_air",
    0.1113,
    "air (mass fractions 0.2320 O2 and 0.7680 N2)"
);

/// The Sutton-Graves relation for 97 % CO2 and 3 % N2 (Mars), as stated in NASA NTRS 20200002354, Eq. (2).
///
/// ```
/// let k = ricemath_edl::heating::SUTTON_GRAVES_MARS.k();
/// assert_eq!(k.value(), 1.83e-4);
/// ```
pub const SUTTON_GRAVES_MARS: ConvectiveSet = ConvectiveSet {
    key: "sutton_graves_mars",
    citation: "Sutton and Graves 1971, as stated in NASA NTRS 20200002354, Eq. (2); read: via",
    form: ConvectiveForm::Direct,
    coefficient: m0(1.83e-4),
};

impl ConvectiveSet {
    /// Keys of the shipped convective sets.
    pub const KEYS: &'static [&'static str] = &[
        "sutton_graves_mars",
        "tr_r376_n2",
        "tr_r376_o2",
        "tr_r376_h2",
        "tr_r376_he",
        "tr_r376_ne",
        "tr_r376_ar",
        "tr_r376_co2",
        "tr_r376_nh3",
        "tr_r376_ch4",
        "tr_r376_air",
    ];

    /// Finds a shipped set by key.
    ///
    /// ```
    /// use ricemath_edl::heating::ConvectiveSet;
    /// assert!(ConvectiveSet::by_key("tr_r376_air").is_some());
    /// assert!(ConvectiveSet::by_key("none").is_none());
    /// ```
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        Some(match key {
            "sutton_graves_mars" => SUTTON_GRAVES_MARS,
            "tr_r376_n2" => TR_R376_N2,
            "tr_r376_o2" => TR_R376_O2,
            "tr_r376_h2" => TR_R376_H2,
            "tr_r376_he" => TR_R376_HE,
            "tr_r376_ne" => TR_R376_NE,
            "tr_r376_ar" => TR_R376_AR,
            "tr_r376_co2" => TR_R376_CO2,
            "tr_r376_nh3" => TR_R376_NH3,
            "tr_r376_ch4" => TR_R376_CH4,
            "tr_r376_air" => TR_R376_AIR,
            _ => return None,
        })
    }
}

/// The heat transfer coefficient `K` of a gas mixture from the base gases: `1/K^2 = sum c_i / K_i^2`
/// (NASA TR R-376 Eq. 44, valid when the wall Prandtl number of the mixture and of its base gases are about equal).
///
/// `parts` holds a set of the form `Enthalpy` and its mass fraction for each base gas. The fractions are above 0
/// and add to 1 (to 1e-9). The standard deviation follows from independent base coefficients.
///
/// # Errors
/// `OutOfRange` for a fraction that is not in (0, 1], fractions that do not add to 1, an empty list, or a set of
/// the form `Direct`.
///
/// ```
/// use ricemath_edl::heating::{mixture_coefficient, TR_R376_CO2, TR_R376_N2};
/// let k = mixture_coefficient(&[(TR_R376_CO2, 0.5), (TR_R376_N2, 0.5)]).unwrap();
/// assert!(k.value() > 0.1112 && k.value() < 0.1210);
/// ```
pub fn mixture_coefficient(parts: &[(ConvectiveSet, f64)]) -> Result<Measured<f64>, Error> {
    if parts.is_empty() {
        return Err(Error::OutOfRange { argument: "parts" });
    }
    let mut total = 0.0;
    let mut s = 0.0;
    for (set, c) in parts {
        if set.form != ConvectiveForm::Enthalpy || !POSITIVE.contains(set.coefficient.value()) {
            return Err(Error::OutOfRange { argument: "parts" });
        }
        if !(c.is_finite() && *c > 0.0 && *c <= 1.0) {
            return Err(Error::OutOfRange { argument: "parts" });
        }
        total += c;
        s += c / sq(set.coefficient.value());
    }
    if (total - 1.0).abs() > SUM_TOLERANCE {
        return Err(Error::OutOfRange { argument: "parts" });
    }
    let k = 1.0 / libm::sqrt(s);
    let mut var = 0.0;
    for (set, c) in parts {
        let ki = set.coefficient.value();
        let d = k * k * k * c / (ki * ki * ki);
        var += sq(d * set.coefficient.std_dev());
    }
    Ok(Measured::known(k, libm::sqrt(var)))
}

/// The coefficients of the Fay and Riddell relation: the constant and the four exponents.
///
/// ```
/// let s = ricemath_edl::heating::FAY_RIDDELL_1958;
/// assert_eq!(s.coefficient.value(), 0.76);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FayRiddellSet {
    /// Key of the set.
    pub key: &'static str,
    /// Citation.
    pub citation: &'static str,
    /// The constant (0.76).
    pub coefficient: Measured<f64>,
    /// Exponent of the Prandtl number (-0.6).
    pub prandtl_exponent: Measured<f64>,
    /// Exponent of `rho_w mu_w` (0.1).
    pub wall_exponent: Measured<f64>,
    /// Exponent of `rho_e mu_e` (0.4).
    pub edge_exponent: Measured<f64>,
    /// Exponent of the Lewis number (0.52).
    pub lewis_exponent: Measured<f64>,
}

/// Fay and Riddell 1958 as stated in NASA NTRS 20200002354, Eq. (1). The constant 0.76 and the exponents are one set.
pub const FAY_RIDDELL_1958: FayRiddellSet = FayRiddellSet {
    key: "fay_riddell_1958",
    citation: "Fay and Riddell 1958, as stated in NASA NTRS 20200002354, Eq. (1); read: via",
    coefficient: m0(ratio(19, 25)),
    prandtl_exponent: m0(ratio(-3, 5)),
    wall_exponent: m0(ratio(1, 10)),
    edge_exponent: m0(ratio(2, 5)),
    lewis_exponent: m0(ratio(13, 25)),
};

/// The coefficients of the radiative relation for Venus, `q = a V^b rho^e_rho R_n^e_r`, in two speed ranges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VenusSet {
    /// Key of the set.
    pub key: &'static str,
    /// Citation.
    pub citation: &'static str,
    /// `a` from `seam_speed` up to `max_speed`.
    pub a_high: Measured<f64>,
    /// `b` from `seam_speed` up to `max_speed`.
    pub b_high: Measured<f64>,
    /// `a` below `seam_speed`.
    pub a_low: Measured<f64>,
    /// `b` below `seam_speed`.
    pub b_low: Measured<f64>,
    /// Exponent of the density.
    pub density_exponent: Measured<f64>,
    /// Exponent of the nose radius.
    pub radius_exponent: Measured<f64>,
    /// Speed where the two parts change, m/s.
    pub seam_speed: f64,
    /// Highest speed, m/s.
    pub max_speed: f64,
    /// Smallest nose radius, m.
    pub min_nose_radius: f64,
    /// Largest nose radius, m.
    pub max_nose_radius: f64,
}

/// Radiative heating at the stagnation point for 96.5 % CO2 and 3.5 % N2, NASA NTRS 20120001655, Eq. (2a) and (2b).
///
/// The two parts do not meet exactly at 10028 m/s: the relative step there is about 0.02 %.
pub const VENUS_RADIATIVE: VenusSet = VenusSet {
    key: "venus_radiative",
    citation: "NASA NTRS 20120001655, Eq. (2a) and (2b); read: direct",
    a_high: m0(8.497e-63),
    b_high: m0(18.0),
    a_low: m0(2.195e-22),
    b_low: m0(7.9),
    density_exponent: m0(1.2),
    radius_exponent: m0(0.49),
    seam_speed: 10028.0,
    max_speed: 12000.0,
    min_nose_radius: 0.20,
    max_nose_radius: 0.75,
};

/// One coefficient of a heating set, as for `settings::named_set_value`.
#[must_use]
pub fn named_set_value(set_key: &str, coefficient: &str) -> Option<Measured<f64>> {
    if let Some(s) = ConvectiveSet::by_key(set_key) {
        return match coefficient {
            "coefficient" => Some(s.coefficient),
            "scatter" => Some(m0(0.0)),
            _ => None,
        };
    }
    if set_key == FAY_RIDDELL_1958.key {
        let s = FAY_RIDDELL_1958;
        return match coefficient {
            "coefficient" => Some(s.coefficient),
            "prandtl_exponent" => Some(s.prandtl_exponent),
            "wall_exponent" => Some(s.wall_exponent),
            "edge_exponent" => Some(s.edge_exponent),
            "lewis_exponent" => Some(s.lewis_exponent),
            "scatter" => Some(m0(0.0)),
            _ => None,
        };
    }
    if set_key == VENUS_RADIATIVE.key {
        let s = VENUS_RADIATIVE;
        return match coefficient {
            "a_high" => Some(s.a_high),
            "b_high" => Some(s.b_high),
            "a_low" => Some(s.a_low),
            "b_low" => Some(s.b_low),
            "density_exponent" => Some(s.density_exponent),
            "radius_exponent" => Some(s.radius_exponent),
            "seam_speed" => Some(m0(s.seam_speed)),
            "scatter" => Some(m0(0.0)),
            "valid_max.speed" => Some(m0(s.max_speed)),
            "valid_min.nose_radius" => Some(m0(s.min_nose_radius)),
            "valid_max.nose_radius" => Some(m0(s.max_nose_radius)),
            _ => None,
        };
    }
    None
}

// ---------------------------------------------------------------------------------------------
// Form generator for functions with a set (or the settings) as first argument
// ---------------------------------------------------------------------------------------------

macro_rules! set_forms {
    ($u:ident, $prop:ident, $core:ident, $set:ty, $n:literal, [$($a:ident),+], $names:expr, $ranges:expr) => {
        #[doc = concat!("`", stringify!($u), "`: the form with one [`Measured`] for each input, in the order of the plain call. The first argument is the set or the settings of the caller.\n\n# Errors\n`UncertainError::Plain` as the plain call; `BadStdDev`; `Unavailable` when a derivative is not finite. The result has a `near_limit` warning when an input plus or minus 2 standard deviations leaves its range.")]
        pub fn $u(set: &$set, $($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            let values = [$($a.value()),+];
            let std_devs = [$($a.std_dev()),+];
            Ok($prop(set, &values, &std_devs, None)?.output)
        }

        #[doc = concat!("`", stringify!($prop), "`: the low-level form with correlated inputs and the full gradient; the standard deviations of the coefficients of the set add their parts to the variance.\n\n# Errors\nAs the `_u` form; `BadCorrelation`.")]
        pub fn $prop(
            set: &$set,
            values: &[f64; $n],
            std_devs: &[f64; $n],
            correlation: Option<&[[f64; $n]; $n]>,
        ) -> Result<Propagated<f64, $n>, UncertainError> {
            let (value, gradient, extra) = $core(set, values)?;
            propagate(value, gradient, values, std_devs, correlation, &$ranges(set), &$names, extra)
        }
    };
}

const fn open(lo: f64, hi: f64) -> Interval {
    Interval {
        lo,
        hi,
        lo_closed: false,
        hi_closed: false,
    }
}

// ---------------------------------------------------------------------------------------------
// a. Convective heat flux (form with the speed)
// ---------------------------------------------------------------------------------------------

fn conv_core(set: &ConvectiveSet, v: &[f64; 3]) -> Result<(f64, [f64; 3], f64), Error> {
    let [rho, speed, rn] = *v;
    check(rho, POSITIVE, "density")?;
    check(speed, POSITIVE, "speed")?;
    check(rn, POSITIVE, "nose_radius")?;
    let k = set.k();
    if !(POSITIVE.contains(k.value()) && k.std_dev().is_finite() && k.std_dev() >= 0.0) {
        return Err(Error::BadSetting {
            setting: "coefficient",
        });
    }
    let q = finite(
        k.value() * libm::sqrt(rho / rn) * speed * speed * speed,
        "speed",
    )?;
    let extra = sq(q / k.value() * k.std_dev());
    Ok((
        q,
        [q / (2.0 * rho), 3.0 * q / speed, -q / (2.0 * rn)],
        extra,
    ))
}

/// Convective heat flux at the stagnation point, `q = k sqrt(rho/R_n) V^3` in W/m^2, with the coefficient of `set`.
///
/// `density` in kg/m^3, `speed` in m/s, `nose_radius` in m; each above 0. A set of the form `Enthalpy` gives `k` from
/// `K` with `p_s = rho V^2`, `h_s = V^2/2`, `h_w = 0` and 1 atm = 101325 Pa; this step is an approximation.
/// The relation is for a cold wall, one point and gas in equilibrium.
///
/// # Errors
/// `OutOfRange`; `NotFinite`; `BadSetting` for a coefficient that is not above 0.
///
/// ```
/// use ricemath_edl::heating::{convective_heat_flux, SUTTON_GRAVES_MARS};
/// let q = convective_heat_flux(1e-4, 5000.0, 1.0, &SUTTON_GRAVES_MARS).unwrap();
/// assert!((q - 1.83e-4 * 0.01 * 1.25e11).abs() < 1.0);
/// ```
pub fn convective_heat_flux(
    density: f64,
    speed: f64,
    nose_radius: f64,
    set: &ConvectiveSet,
) -> Result<f64, Error> {
    Ok(conv_core(set, &[density, speed, nose_radius])?.0)
}

set_forms!(
    convective_heat_flux_u,
    convective_heat_flux_propagate,
    conv_core,
    ConvectiveSet,
    3,
    [density, speed, nose_radius],
    ["density", "speed", "nose_radius"],
    |_s: &ConvectiveSet| [POSITIVE; 3]
);

// ---------------------------------------------------------------------------------------------
// a2. Convective heat flux in the form of NASA TR R-376
// ---------------------------------------------------------------------------------------------

fn conv_h_core(set: &ConvectiveSet, v: &[f64; 4]) -> Result<(f64, [f64; 4], f64), Error> {
    let [ps, rn, hs, hw] = *v;
    check(ps, POSITIVE, "stagnation_pressure")?;
    check(rn, POSITIVE, "nose_radius")?;
    check(hw, NON_NEGATIVE, "wall_enthalpy")?;
    check(hs, open(hw, f64::INFINITY), "stagnation_enthalpy")?;
    if set.form != ConvectiveForm::Enthalpy {
        return Err(Error::OutOfRange { argument: "set" });
    }
    let kk = set.coefficient;
    if !(POSITIVE.contains(kk.value()) && kk.std_dev().is_finite() && kk.std_dev() >= 0.0) {
        return Err(Error::BadSetting {
            setting: "coefficient",
        });
    }
    let dh = hs - hw;
    let f = kk.value() * libm::sqrt(ps / ATM / rn);
    let q = finite(f * dh, "stagnation_pressure")?;
    let extra = sq(q / kk.value() * kk.std_dev());
    Ok((q, [q / (2.0 * ps), -q / (2.0 * rn), f, -f], extra))
}

/// Convective heat flux in the form of NASA TR R-376, `q = K sqrt(p_s/R_n) (h_s - h_w)` in W/m^2, with `p_s` in atm
/// inside the formula (the argument is in Pa; 1 atm = 101325 Pa).
///
/// `stagnation_pressure` in Pa, `nose_radius` in m, `stagnation_enthalpy` and `wall_enthalpy` in J/kg with
/// `0 <= h_w < h_s`. `set` must have the form `Enthalpy`.
///
/// # Errors
/// `OutOfRange` (also for a set of the form `Direct`); `NotFinite`; `BadSetting`.
///
/// ```
/// use ricemath_edl::heating::{convective_heat_flux_enthalpy, TR_R376_AIR};
/// let q = convective_heat_flux_enthalpy(101325.0, 1.0, 1.0e7, 0.0, &TR_R376_AIR).unwrap();
/// assert!((q - 0.1113 * 1.0e7).abs() < 1e-3);
/// ```
pub fn convective_heat_flux_enthalpy(
    stagnation_pressure: f64,
    nose_radius: f64,
    stagnation_enthalpy: f64,
    wall_enthalpy: f64,
    set: &ConvectiveSet,
) -> Result<f64, Error> {
    Ok(conv_h_core(
        set,
        &[
            stagnation_pressure,
            nose_radius,
            stagnation_enthalpy,
            wall_enthalpy,
        ],
    )?
    .0)
}

set_forms!(
    convective_heat_flux_enthalpy_u,
    convective_heat_flux_enthalpy_propagate,
    conv_h_core,
    ConvectiveSet,
    4,
    [
        stagnation_pressure,
        nose_radius,
        stagnation_enthalpy,
        wall_enthalpy
    ],
    [
        "stagnation_pressure",
        "nose_radius",
        "stagnation_enthalpy",
        "wall_enthalpy"
    ],
    |_s: &ConvectiveSet| [POSITIVE, POSITIVE, open(0.0, f64::INFINITY), NON_NEGATIVE]
);

// ---------------------------------------------------------------------------------------------
// b. Newtonian velocity gradient and Fay and Riddell
// ---------------------------------------------------------------------------------------------

fn grad_core(v: &[f64; 4]) -> Result<(f64, [f64; 4]), Error> {
    let [rn, pe, pinf, rho] = *v;
    check(rn, POSITIVE, "nose_radius")?;
    check(pinf, NON_NEGATIVE, "p_inf")?;
    check(pe, open(pinf, f64::INFINITY), "p_e")?;
    check(rho, POSITIVE, "rho_e")?;
    let g = finite(libm::sqrt(2.0 * (pe - pinf) / rho) / rn, "p_e")?;
    let d = g / (2.0 * (pe - pinf));
    Ok((g, [-g / rn, d, -d, -g / (2.0 * rho)]))
}

/// Newtonian velocity gradient at the stagnation point, `(1/R_n) sqrt(2 (p_e - p_inf)/rho_e)` in 1/s.
///
/// `nose_radius` in m, `p_e` (stagnation pressure) and `p_inf` in Pa with `p_e > p_inf >= 0`, `rho_e` in kg/m^3.
/// Derived (Newtonian flow; read: none; locator: missing).
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let g = ricemath_edl::heating::newtonian_velocity_gradient(0.5, 1.0e5, 0.0, 0.5).unwrap();
/// assert!((g - 2.0 * 4.0e5_f64.sqrt()).abs() < 1e-9);
/// ```
pub fn newtonian_velocity_gradient(
    nose_radius: f64,
    p_e: f64,
    p_inf: f64,
    rho_e: f64,
) -> Result<f64, Error> {
    Ok(grad_core(&[nose_radius, p_e, p_inf, rho_e])?.0)
}

/// The form of [`newtonian_velocity_gradient`] with one [`Measured`] for each input.
///
/// # Errors
/// As the plain call; `BadStdDev`.
pub fn newtonian_velocity_gradient_u(
    nose_radius: Measured<f64>,
    p_e: Measured<f64>,
    p_inf: Measured<f64>,
    rho_e: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let values = [
        nose_radius.value(),
        p_e.value(),
        p_inf.value(),
        rho_e.value(),
    ];
    let sds = [
        nose_radius.std_dev(),
        p_e.std_dev(),
        p_inf.std_dev(),
        rho_e.std_dev(),
    ];
    Ok(newtonian_velocity_gradient_propagate(&values, &sds, None)?.output)
}

/// The low-level form of [`newtonian_velocity_gradient`]: correlated inputs and the full gradient.
///
/// # Errors
/// As the `_u` form; `BadCorrelation`.
pub fn newtonian_velocity_gradient_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    let (value, gradient) = grad_core(values)?;
    propagate(
        value,
        gradient,
        values,
        std_devs,
        correlation,
        &[POSITIVE, POSITIVE, NON_NEGATIVE, POSITIVE],
        &["nose_radius", "p_e", "p_inf", "rho_e"],
        0.0,
    )
}

fn fr_core(set: &FayRiddellSet, v: &[f64; 10]) -> Result<(f64, [f64; 10], f64), Error> {
    let [rho_e, mu_e, rho_w, mu_w, h_e, h_w, h_d, pr, le, du] = *v;
    check(rho_e, POSITIVE, "rho_e")?;
    check(mu_e, POSITIVE, "mu_e")?;
    check(rho_w, POSITIVE, "rho_w")?;
    check(mu_w, POSITIVE, "mu_w")?;
    check(h_w, NON_NEGATIVE, "h_w")?;
    check(h_e, open(h_w, f64::INFINITY), "h_e")?;
    check(h_d, NON_NEGATIVE, "h_dissociation")?;
    check(pr, POSITIVE, "prandtl")?;
    check(le, POSITIVE, "lewis")?;
    check(du, POSITIVE, "velocity_gradient")?;
    let c = set.coefficient;
    let (ep, ew, ee, el) = (
        set.prandtl_exponent,
        set.wall_exponent,
        set.edge_exponent,
        set.lewis_exponent,
    );
    for x in [c, ep, ew, ee, el] {
        if !(x.value().is_finite() && x.std_dev().is_finite() && x.std_dev() >= 0.0) {
            return Err(Error::BadSetting {
                setting: "fay_riddell",
            });
        }
    }
    if c.value() <= 0.0 {
        return Err(Error::BadSetting {
            setting: "coefficient",
        });
    }
    let le_pow = libm::pow(le, el.value());
    let bracket = 1.0 + (le_pow - 1.0) * h_d / h_e;
    if !(bracket.is_finite() && bracket > 0.0) {
        return Err(Error::NotFinite { argument: "lewis" });
    }
    let wall = rho_w * mu_w;
    let edge = rho_e * mu_e;
    let dh = h_e - h_w;
    let q = c.value()
        * libm::pow(pr, ep.value())
        * libm::pow(wall, ew.value())
        * libm::pow(edge, ee.value())
        * bracket
        * dh
        * libm::sqrt(du);
    let q = finite(q, "rho_e")?;
    let db_dle = el.value() * libm::pow(le, el.value() - 1.0) * h_d / h_e;
    let gradient = [
        ee.value() * q / rho_e,
        ee.value() * q / mu_e,
        ew.value() * q / rho_w,
        ew.value() * q / mu_w,
        q / dh - q / bracket * (le_pow - 1.0) * h_d / (h_e * h_e),
        -q / dh,
        q / bracket * (le_pow - 1.0) / h_e,
        ep.value() * q / pr,
        q / bracket * db_dle,
        q / (2.0 * du),
    ];
    let db_dexp = libm::log(le) * le_pow * h_d / h_e;
    let parts = [
        q / c.value() * c.std_dev(),
        q * libm::log(pr) * ep.std_dev(),
        q * libm::log(wall) * ew.std_dev(),
        q * libm::log(edge) * ee.std_dev(),
        q / bracket * db_dexp * el.std_dev(),
    ];
    let extra = parts.iter().map(|p| p * p).sum();
    Ok((q, gradient, extra))
}

/// Laminar convective heat flux at the stagnation point (Fay and Riddell 1958) in W/m^2, with the set
/// [`FAY_RIDDELL_1958`]:
/// `q = C Pr^-0.6 (rho_w mu_w)^0.1 (rho_e mu_e)^0.4 [1 + (Le^0.52 - 1) h_D/h_e] (h_e - h_w) sqrt(du_e/dx)`.
///
/// Arguments: `rho_e`, `rho_w` in kg/m^3, `mu_e`, `mu_w` in Pa s, `h_e`, `h_w`, `h_dissociation` in J/kg
/// (`0 <= h_w < h_e`, `h_dissociation >= 0`), `prandtl`, `lewis` (above 0), `velocity_gradient` in 1/s (above 0;
/// see [`newtonian_velocity_gradient`]). With `lewis` = 1 the bracket is 1. The relation is for a cold wall and
/// gas in equilibrium.
///
/// # Errors
/// `OutOfRange`; `NotFinite` (also for a bracket that is not above 0).
///
/// ```
/// let q = ricemath_edl::heating::fay_riddell_heat_flux(
///     0.01, 1.0e-4, 1.0, 1.0e-4, 2.0e7, 1.0e6, 1.0e7, 0.71, 1.4, 5000.0).unwrap();
/// assert!(q > 0.0);
/// ```
pub fn fay_riddell_heat_flux(
    rho_e: f64,
    mu_e: f64,
    rho_w: f64,
    mu_w: f64,
    h_e: f64,
    h_w: f64,
    h_dissociation: f64,
    prandtl: f64,
    lewis: f64,
    velocity_gradient: f64,
) -> Result<f64, Error> {
    fay_riddell_heat_flux_with(
        &FAY_RIDDELL_1958,
        rho_e,
        mu_e,
        rho_w,
        mu_w,
        h_e,
        h_w,
        h_dissociation,
        prandtl,
        lewis,
        velocity_gradient,
    )
}

/// [`fay_riddell_heat_flux`] with the set of the caller (its first argument).
///
/// # Errors
/// As the plain call; `BadSetting` for a coefficient that is not finite or not above 0.
///
/// ```
/// use ricemath_edl::heating::{fay_riddell_heat_flux_with, FAY_RIDDELL_1958};
/// let q = fay_riddell_heat_flux_with(&FAY_RIDDELL_1958,
///     0.01, 1.0e-4, 1.0, 1.0e-4, 2.0e7, 1.0e6, 1.0e7, 0.71, 1.0, 5000.0).unwrap();
/// assert!(q > 0.0);
/// ```
pub fn fay_riddell_heat_flux_with(
    set: &FayRiddellSet,
    rho_e: f64,
    mu_e: f64,
    rho_w: f64,
    mu_w: f64,
    h_e: f64,
    h_w: f64,
    h_dissociation: f64,
    prandtl: f64,
    lewis: f64,
    velocity_gradient: f64,
) -> Result<f64, Error> {
    Ok(fr_core(
        set,
        &[
            rho_e,
            mu_e,
            rho_w,
            mu_w,
            h_e,
            h_w,
            h_dissociation,
            prandtl,
            lewis,
            velocity_gradient,
        ],
    )?
    .0)
}

set_forms!(
    fay_riddell_heat_flux_u,
    fay_riddell_heat_flux_propagate,
    fr_core,
    FayRiddellSet,
    10,
    [
        rho_e,
        mu_e,
        rho_w,
        mu_w,
        h_e,
        h_w,
        h_dissociation,
        prandtl,
        lewis,
        velocity_gradient
    ],
    [
        "rho_e",
        "mu_e",
        "rho_w",
        "mu_w",
        "h_e",
        "h_w",
        "h_dissociation",
        "prandtl",
        "lewis",
        "velocity_gradient"
    ],
    |_s: &FayRiddellSet| [
        POSITIVE,
        POSITIVE,
        POSITIVE,
        POSITIVE,
        POSITIVE,
        NON_NEGATIVE,
        NON_NEGATIVE,
        POSITIVE,
        POSITIVE,
        POSITIVE
    ]
);

// ---------------------------------------------------------------------------------------------
// c. Radiative heat flux for Venus
// ---------------------------------------------------------------------------------------------

/// One branch of the Venus relation: `high` selects the part from the seam speed up.
fn venus_branch(set: &VenusSet, v: &[f64; 3], high: bool) -> Result<(f64, [f64; 3], f64), Error> {
    let [rho, speed, rn] = *v;
    check(rho, POSITIVE, "density")?;
    check(
        speed,
        Interval {
            lo: 0.0,
            hi: set.max_speed,
            lo_closed: false,
            hi_closed: true,
        },
        "speed",
    )?;
    check(
        rn,
        Interval {
            lo: set.min_nose_radius,
            hi: set.max_nose_radius,
            lo_closed: true,
            hi_closed: true,
        },
        "nose_radius",
    )?;
    let (a, b) = if high {
        (set.a_high, set.b_high)
    } else {
        (set.a_low, set.b_low)
    };
    let (er, es) = (set.density_exponent, set.radius_exponent);
    for x in [a, b, er, es] {
        if !(x.value().is_finite() && x.std_dev().is_finite() && x.std_dev() >= 0.0) {
            return Err(Error::BadSetting {
                setting: "venus_radiative",
            });
        }
    }
    if a.value() <= 0.0 {
        return Err(Error::BadSetting {
            setting: "coefficient",
        });
    }
    let q = finite(
        a.value()
            * libm::pow(speed, b.value())
            * libm::pow(rho, er.value())
            * libm::pow(rn, es.value()),
        "speed",
    )?;
    let parts = [
        q / a.value() * a.std_dev(),
        q * libm::log(speed) * b.std_dev(),
        q * libm::log(rho) * er.std_dev(),
        q * libm::log(rn) * es.std_dev(),
    ];
    let extra = parts.iter().map(|p| p * p).sum();
    Ok((
        q,
        [
            er.value() * q / rho,
            b.value() * q / speed,
            es.value() * q / rn,
        ],
        extra,
    ))
}

fn venus_core(set: &VenusSet, v: &[f64; 3]) -> Result<(f64, [f64; 3], f64), Error> {
    venus_branch(set, v, v[1] >= set.seam_speed)
}

/// Radiative heat flux at the stagnation point for the atmosphere of Venus (96.5 % CO2, 3.5 % N2) in W/m^2:
/// `q = a V^b rho^1.2 R_n^0.49` with the set [`VENUS_RADIATIVE`]. For 10028 m/s up to 12000 m/s `a = 8.497e-63`,
/// `b = 18`; below 10028 m/s `a = 2.195e-22`, `b = 7.9`.
///
/// `density` in kg/m^3, `speed` in m/s (above 0, at most 12000), `nose_radius` in m (0.20 to 0.75). The two parts
/// do not meet exactly at 10028 m/s: the value of the upper part there is about 0.02 % above the value of the
/// lower part. The source gives the stagnation pressure range 1 to 10 atm for the fit; this function cannot check it.
/// The relation is no heat shield design.
///
/// # Errors
/// `OutOfRange` outside the limits; `NotFinite`.
///
/// ```
/// let q = ricemath_edl::heating::radiative_heat_flux_venus(2.0e-3, 11000.0, 0.5).unwrap();
/// assert!(q > 0.0);
/// ```
pub fn radiative_heat_flux_venus(density: f64, speed: f64, nose_radius: f64) -> Result<f64, Error> {
    radiative_heat_flux_venus_with(&VENUS_RADIATIVE, density, speed, nose_radius)
}

/// [`radiative_heat_flux_venus`] with the set of the caller (first argument).
///
/// # Errors
/// As the plain call.
///
/// ```
/// use ricemath_edl::heating::{radiative_heat_flux_venus_with, VENUS_RADIATIVE};
/// assert!(radiative_heat_flux_venus_with(&VENUS_RADIATIVE, 1e-3, 9000.0, 0.3).unwrap() > 0.0);
/// ```
pub fn radiative_heat_flux_venus_with(
    set: &VenusSet,
    density: f64,
    speed: f64,
    nose_radius: f64,
) -> Result<f64, Error> {
    Ok(venus_core(set, &[density, speed, nose_radius])?.0)
}

/// The form of [`radiative_heat_flux_venus`] with one [`Measured`] for each input.
///
/// # Errors
/// As the plain call; `BadStdDev`; `Unavailable` when the seam speed is within 2 standard deviations of the speed
/// and the step of the value there is above 1 % of the standard deviation.
///
/// ```
/// use ricemath_edl::{Measured, heating::{radiative_heat_flux_venus_u, VENUS_RADIATIVE}};
/// let r = radiative_heat_flux_venus_u(&VENUS_RADIATIVE, Measured::exact(2.0e-3),
///     Measured::new(11000.0, 50.0).unwrap(), Measured::exact(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
pub fn radiative_heat_flux_venus_u(
    set: &VenusSet,
    density: Measured<f64>,
    speed: Measured<f64>,
    nose_radius: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let values = [density.value(), speed.value(), nose_radius.value()];
    let sds = [density.std_dev(), speed.std_dev(), nose_radius.std_dev()];
    Ok(radiative_heat_flux_venus_propagate(set, &values, &sds, None)?.output)
}

/// The low-level form of [`radiative_heat_flux_venus`]. Near the seam speed (within 2 standard deviations of the
/// speed): the side with the larger standard deviation and a `near_limit` warning when the step is at most 1 % of
/// that standard deviation, else `Unavailable`.
///
/// # Errors
/// As the `_u` form; `BadCorrelation`.
pub fn radiative_heat_flux_venus_propagate(
    set: &VenusSet,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let ranges = [
        POSITIVE,
        Interval {
            lo: 0.0,
            hi: set.max_speed,
            lo_closed: false,
            hi_closed: true,
        },
        Interval {
            lo: set.min_nose_radius,
            hi: set.max_nose_radius,
            lo_closed: true,
            hi_closed: true,
        },
    ];
    let names = ["density", "speed", "nose_radius"];
    let (value, gradient, extra) = venus_core(set, values)?;
    let sd_v = std_devs[1];
    if sd_v.is_finite() && sd_v > 0.0 && (values[1] - set.seam_speed).abs() < 2.0 * sd_v {
        let at = [values[0], set.seam_speed, values[2]];
        let hi = venus_branch(set, &at, true)?;
        let lo = venus_branch(set, &at, false)?;
        let step = (hi.0 - lo.0).abs();
        let a = venus_branch(set, values, true)?;
        let b = venus_branch(set, values, false)?;
        let pa = propagate(
            a.0,
            a.1,
            values,
            std_devs,
            correlation,
            &ranges,
            &names,
            a.2,
        )?;
        let pb = propagate(
            b.0,
            b.1,
            values,
            std_devs,
            correlation,
            &ranges,
            &names,
            b.2,
        )?;
        let mut best = if pa.output.std_dev >= pb.output.std_dev {
            pa
        } else {
            pb
        };
        if step > STEP_FRACTION * best.output.std_dev {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the speed is within 2 standard deviations of the seam of the two parts",
            }));
        }
        best.output.warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "speed",
        });
        return Ok(best);
    }
    propagate(
        value,
        gradient,
        values,
        std_devs,
        correlation,
        &ranges,
        &names,
        extra,
    )
}

// ---------------------------------------------------------------------------------------------
// d. Radiative equilibrium temperature
// ---------------------------------------------------------------------------------------------

fn sigma(settings: &Settings) -> Result<Measured<f64>, Error> {
    let s = settings.constants.stefan_boltzmann_constant;
    if POSITIVE.contains(s.value()) && s.std_dev().is_finite() && s.std_dev() >= 0.0 {
        Ok(s)
    } else {
        Err(Error::BadSetting {
            setting: "constants.stefan_boltzmann_constant",
        })
    }
}

fn eq_core(settings: &Settings, v: &[f64; 2]) -> Result<(f64, [f64; 2], f64), Error> {
    let [q, eps] = *v;
    check(q, POSITIVE, "heat_flux")?;
    check(
        eps,
        Interval {
            lo: 0.0,
            hi: 1.0,
            lo_closed: false,
            hi_closed: true,
        },
        "emissivity",
    )?;
    let s = sigma(settings)?;
    let t = finite(libm::sqrt(libm::sqrt(q / (eps * s.value()))), "heat_flux")?;
    let extra = sq(t / (4.0 * s.value()) * s.std_dev());
    Ok((t, [t / (4.0 * q), -t / (4.0 * eps)], extra))
}

/// Radiative equilibrium wall temperature, `T = (q / (eps sigma))^(1/4)` in K, with the default settings.
///
/// `heat_flux` in W/m^2 (above 0), `emissivity` in (0, 1]. Derived from the balance `q = eps sigma T^4`
/// (read: none; locator: missing).
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let t = ricemath_edl::heating::radiative_equilibrium_temperature(1.0e6, 0.85).unwrap();
/// assert!((t - 2134.235475).abs() < 1e-5);
/// ```
pub fn radiative_equilibrium_temperature(heat_flux: f64, emissivity: f64) -> Result<f64, Error> {
    radiative_equilibrium_temperature_with(&Settings::DEFAULT, heat_flux, emissivity)
}

/// [`radiative_equilibrium_temperature`] with the settings of the caller (`constants.stefan_boltzmann_constant`).
///
/// # Errors
/// As the plain call; `BadSetting`.
///
/// ```
/// use ricemath_edl::{Settings, heating::radiative_equilibrium_temperature_with};
/// assert!(radiative_equilibrium_temperature_with(&Settings::DEFAULT, 1.0e6, 0.85).unwrap() > 2000.0);
/// ```
pub fn radiative_equilibrium_temperature_with(
    settings: &Settings,
    heat_flux: f64,
    emissivity: f64,
) -> Result<f64, Error> {
    Ok(eq_core(settings, &[heat_flux, emissivity])?.0)
}

set_forms!(
    radiative_equilibrium_temperature_u,
    radiative_equilibrium_temperature_propagate,
    eq_core,
    Settings,
    2,
    [heat_flux, emissivity],
    ["heat_flux", "emissivity"],
    |_s: &Settings| [
        POSITIVE,
        Interval {
            lo: 0.0,
            hi: 1.0,
            lo_closed: false,
            hi_closed: true
        }
    ]
);

// ---------------------------------------------------------------------------------------------
// e. Ablation
// ---------------------------------------------------------------------------------------------

fn mass_core(v: &[f64; 2]) -> Result<(f64, [f64; 2]), Error> {
    let [q_load, qs] = *v;
    check(q_load, POSITIVE, "heat_load")?;
    check(qs, POSITIVE, "effective_heat_of_ablation")?;
    let m = finite(q_load / qs, "heat_load")?;
    Ok((m, [1.0 / qs, -m / qs]))
}

/// Ablated mass per area, `Q / q*` in kg/m^2 (derived from the energy balance; read: none; locator: missing).
///
/// `heat_load` `Q` in J/m^2 and `effective_heat_of_ablation` `q*` in J/kg; each above 0. This is a first estimate,
/// not a heat shield design.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// assert_eq!(ricemath_edl::heating::ablated_mass_per_area(3.0e7, 1.0e7).unwrap(), 3.0);
/// ```
pub fn ablated_mass_per_area(
    heat_load: f64,
    effective_heat_of_ablation: f64,
) -> Result<f64, Error> {
    Ok(mass_core(&[heat_load, effective_heat_of_ablation])?.0)
}

/// The form of [`ablated_mass_per_area`] with one [`Measured`] for each input.
///
/// # Errors
/// As the plain call; `BadStdDev`.
pub fn ablated_mass_per_area_u(
    heat_load: Measured<f64>,
    effective_heat_of_ablation: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let values = [heat_load.value(), effective_heat_of_ablation.value()];
    let sds = [heat_load.std_dev(), effective_heat_of_ablation.std_dev()];
    Ok(ablated_mass_per_area_propagate(&values, &sds, None)?.output)
}

/// The low-level form of [`ablated_mass_per_area`].
///
/// # Errors
/// As the `_u` form; `BadCorrelation`.
pub fn ablated_mass_per_area_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let (value, gradient) = mass_core(values)?;
    propagate(
        value,
        gradient,
        values,
        std_devs,
        correlation,
        &[POSITIVE; 2],
        &["heat_load", "effective_heat_of_ablation"],
        0.0,
    )
}

fn rec_core(v: &[f64; 3]) -> Result<(f64, [f64; 3]), Error> {
    let [q_load, qs, rho] = *v;
    check(rho, POSITIVE, "density")?;
    let (m, g) = mass_core(&[q_load, qs])?;
    let s = finite(m / rho, "heat_load")?;
    Ok((s, [g[0] / rho, g[1] / rho, -s / rho]))
}

/// Recession depth, `Q / (q* rho)` in m (derived; read: none; locator: missing).
///
/// `heat_load` in J/m^2, `effective_heat_of_ablation` in J/kg, `density` of the material in kg/m^3; each above 0.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// assert_eq!(ricemath_edl::heating::recession_depth(3.0e7, 1.0e7, 1500.0).unwrap(), 0.002);
/// ```
pub fn recession_depth(
    heat_load: f64,
    effective_heat_of_ablation: f64,
    density: f64,
) -> Result<f64, Error> {
    Ok(rec_core(&[heat_load, effective_heat_of_ablation, density])?.0)
}

/// The form of [`recession_depth`] with one [`Measured`] for each input.
///
/// # Errors
/// As the plain call; `BadStdDev`.
pub fn recession_depth_u(
    heat_load: Measured<f64>,
    effective_heat_of_ablation: Measured<f64>,
    density: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let values = [
        heat_load.value(),
        effective_heat_of_ablation.value(),
        density.value(),
    ];
    let sds = [
        heat_load.std_dev(),
        effective_heat_of_ablation.std_dev(),
        density.std_dev(),
    ];
    Ok(recession_depth_propagate(&values, &sds, None)?.output)
}

/// The low-level form of [`recession_depth`].
///
/// # Errors
/// As the `_u` form; `BadCorrelation`.
pub fn recession_depth_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let (value, gradient) = rec_core(values)?;
    propagate(
        value,
        gradient,
        values,
        std_devs,
        correlation,
        &[POSITIVE; 3],
        &["heat_load", "effective_heat_of_ablation", "density"],
        0.0,
    )
}

// ---------------------------------------------------------------------------------------------
// f. Shock standoff
// ---------------------------------------------------------------------------------------------

fn standoff_core(v: &[f64; 3]) -> Result<(f64, [f64; 3]), Error> {
    let [mach, a, b] = *v;
    check(mach, open(1.0, f64::INFINITY), "mach")?;
    check(a, POSITIVE, "a")?;
    check(b, open(f64::NEG_INFINITY, f64::INFINITY), "b")?;
    let m2 = mach * mach;
    let r = finite(a * libm::exp(b / m2), "b")?;
    Ok((r, [-2.0 * b * r / (m2 * mach), r / a, r / m2]))
}

/// Shock standoff distance over the radius, `a exp(b / M^2)` (the form of Billig 1967; read: none; locator:
/// missing).
///
/// `mach` above 1; `a` above 0 and `b` finite are the coefficients of the caller. The library holds no numbers for
/// `a` and `b`: the open sources that were read do not print them. The result has no unit.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let r = ricemath_edl::heating::shock_standoff_ratio(2.0, 0.5, 0.0).unwrap();
/// assert_eq!(r, 0.5);
/// ```
pub fn shock_standoff_ratio(mach: f64, a: f64, b: f64) -> Result<f64, Error> {
    Ok(standoff_core(&[mach, a, b])?.0)
}

/// The form of [`shock_standoff_ratio`] with one [`Measured`] for each input.
///
/// # Errors
/// As the plain call; `BadStdDev`.
pub fn shock_standoff_ratio_u(
    mach: Measured<f64>,
    a: Measured<f64>,
    b: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let values = [mach.value(), a.value(), b.value()];
    let sds = [mach.std_dev(), a.std_dev(), b.std_dev()];
    Ok(shock_standoff_ratio_propagate(&values, &sds, None)?.output)
}

/// The low-level form of [`shock_standoff_ratio`].
///
/// # Errors
/// As the `_u` form; `BadCorrelation`.
pub fn shock_standoff_ratio_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let (value, gradient) = standoff_core(values)?;
    propagate(
        value,
        gradient,
        values,
        std_devs,
        correlation,
        &[
            open(1.0, f64::INFINITY),
            POSITIVE,
            open(f64::NEG_INFINITY, f64::INFINITY),
        ],
        &["mach", "a", "b"],
        0.0,
    )
}
