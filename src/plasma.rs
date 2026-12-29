//! Thermal ionization, plasma frequency, critical electron density, Debye length and radio blackout.
//!
//! Units are SI (K, Pa, 1/m^3, Hz, m). The ionization energy is in electron volts (`ionization_energy_ev`) and
//! an attenuation is in dB (`attenuation_db_per_m`). All relations are derived again from the definitions in the
//! doc of each function. Citation of the methods (Saha equation, cold plasma dispersion relation, Debye length):
//! derived from the definition; read: none; locator: missing.
//!
//! Each function has the forms of `spec/uncertainty.md` section 2: `name`, `name_with` (the settings of the
//! caller), `name_u` and `name_propagate`. [`is_blacked_out`] returns a flag and has `name` and `name_with` only.
//! [`plasma_refractive_index`] has two outputs (the real and the imaginary part); its `_u` form returns the two
//! parts and its `_propagate` form returns two [`Propagated`] values.
//!
//! Settings used: `vacuum_permittivity` (field of [`Settings`]) and the constants `elementary_charge`,
//! `electron_mass`, `boltzmann_constant`, `planck_constant` and `speed_of_light`.
//!
//! Common radio bands are examples, not settings: GPS L1 is 1575.42 MHz, GPS L2 is 1227.60 MHz, S band
//! telemetry is about 2.2 GHz, X band is about 8 to 12 GHz.
#![expect(
    clippy::indexing_slicing,
    reason = "fixed-size arrays are indexed by constant or loop-bounded positions"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::trivially_copy_pass_by_ref,
    clippy::manual_midpoint,
    reason = "names follow the symbols of the formulas; the signature is kept for the public call form; the form of the formula is kept for the same bits"
)]

use crate::entry::{Interval, NON_NEGATIVE, POSITIVE, check, finite, propagate};
use crate::error::Error;
use crate::settings::Settings;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use core::f64::consts::{LOG10_E, PI};

/// Decibel factor `20 log10(e)`: nepers to dB for an amplitude.
const DB_PER_NEPER: f64 = 20.0 * LOG10_E;

/// The six numbers of the settings that the functions of this module use, in this order.
const NSET: usize = 6;
const EPS0: usize = 0;
const ME: usize = 1;
const QE: usize = 2;
const KB: usize = 3;
const PLANCK: usize = 4;
const C0: usize = 5;
const SET_NAMES: [&str; NSET] = [
    "vacuum_permittivity",
    "constants.electron_mass",
    "constants.elementary_charge",
    "constants.boltzmann_constant",
    "constants.planck_constant",
    "constants.speed_of_light",
];

/// The checked settings of this module.
struct Consts {
    /// Values in the order of `SET_NAMES`.
    v: [f64; NSET],
    /// Standard deviations in the same order.
    sd: [f64; NSET],
}

fn consts(s: &Settings) -> Result<Consts, Error> {
    let c = &s.constants;
    let all = [
        s.vacuum_permittivity,
        c.electron_mass,
        c.elementary_charge,
        c.boltzmann_constant,
        c.planck_constant,
        c.speed_of_light,
    ];
    let mut v = [0.0; NSET];
    let mut sd = [0.0; NSET];
    for i in 0..NSET {
        let m = all[i];
        if !(POSITIVE.contains(m.value()) && m.std_dev().is_finite() && m.std_dev() >= 0.0) {
            return Err(Error::BadSetting {
                setting: SET_NAMES[i],
            });
        }
        v[i] = m.value();
        sd[i] = m.std_dev();
    }
    Ok(Consts { v, sd })
}

fn sq(x: f64) -> f64 {
    x * x
}

/// Variance from the settings: the sum of (partial derivative times standard deviation) squared.
fn set_var(c: &Consts, part: &[f64; NSET]) -> f64 {
    let mut var = 0.0;
    for i in 0..NSET {
        var += sq(part[i] * c.sd[i]);
    }
    var
}

/// What a core gives: the value, the partials of the inputs and the partials of the settings.
type Core<const N: usize> = (f64, [f64; N], [f64; NSET]);

const TWO_PI: f64 = 2.0 * PI;

// ---------------------------------------------------------------------------------------------
// Saha equation
// ---------------------------------------------------------------------------------------------

/// `x`, `1 - x^2`, `t = ln A` and the partials of `t` for the Saha equation.
struct Saha {
    x: f64,
    /// d x / d t
    dxdt: f64,
    /// Partials of `t` with respect to temperature, pressure, energy, ratio.
    dt_in: [f64; 4],
    /// Partials of `t` with respect to the settings.
    dt_set: [f64; NSET],
}

fn saha(c: &Consts, v: &[f64; 4]) -> Result<Saha, Error> {
    let [temp, p, chi_ev, g] = *v;
    check(temp, POSITIVE, "temperature")?;
    check(p, POSITIVE, "pressure")?;
    check(chi_ev, POSITIVE, "ionization_energy_ev")?;
    check(g, POSITIVE, "partition_ratio")?;
    let [_, me, qe, k, h, _] = c.v;
    let kt = k * temp;
    let chi = chi_ev * qe;
    // t = ln A, A = S k T / p, S = 2 g (2 pi m_e k T / h^2)^(3/2) exp(-chi / (k T)).
    let t = libm::log(2.0 * g) + 1.5 * libm::log(TWO_PI * me * kt / (h * h)) - chi / kt
        + libm::log(kt / p);
    let t = finite(t, "temperature")?;
    // x^2 = A / (1 + A) = 1 / (1 + exp(-t)); a small x is exp(t/2) / sqrt(1 + exp(t)) and never 0 too early.
    let (x, omx2) = if t < 0.0 {
        let e = libm::exp(t);
        (libm::exp(0.5 * t) / libm::sqrt(1.0 + e), 1.0 / (1.0 + e))
    } else {
        let e = libm::exp(-t);
        (1.0 / libm::sqrt(1.0 + e), e / (1.0 + e))
    };
    let mut dt_set = [0.0; NSET];
    dt_set[ME] = 1.5 / me;
    dt_set[QE] = -chi_ev / kt;
    dt_set[KB] = 2.5 / k + chi / (k * kt);
    dt_set[PLANCK] = -3.0 / h;
    Ok(Saha {
        x,
        dxdt: 0.5 * x * omx2,
        dt_in: [2.5 / temp + chi / (kt * temp), -1.0 / p, -qe / kt, 1.0 / g],
        dt_set,
    })
}

fn ion_core(c: &Consts, v: &[f64; 4]) -> Result<Core<4>, Error> {
    let s = saha(c, v)?;
    let mut gi = [0.0; 4];
    let mut gs = [0.0; NSET];
    for i in 0..4 {
        gi[i] = s.dxdt * s.dt_in[i];
    }
    for i in 0..NSET {
        gs[i] = s.dxdt * s.dt_set[i];
    }
    Ok((s.x, gi, gs))
}

fn dens_core(c: &Consts, v: &[f64; 4]) -> Result<Core<4>, Error> {
    let s = saha(c, v)?;
    let [temp, p, _, _] = *v;
    let k = c.v[KB];
    let u = s.x / (1.0 + s.x);
    let du = 1.0 / sq(1.0 + s.x) * s.dxdt;
    let total = p / (k * temp);
    let n = finite(u * total, "pressure")?;
    let mut gi = [0.0; 4];
    for i in 0..4 {
        gi[i] = total * du * s.dt_in[i];
    }
    gi[0] -= n / temp;
    gi[1] += u / (k * temp);
    let mut gs = [0.0; NSET];
    for i in 0..NSET {
        gs[i] = total * du * s.dt_set[i];
    }
    gs[KB] -= n / k;
    Ok((n, gi, gs))
}

const ION_RANGES: [Interval; 4] = [POSITIVE; 4];
const ION_NAMES: [&str; 4] = [
    "temperature",
    "pressure",
    "ionization_energy_ev",
    "partition_ratio",
];

/// Generates the four forms of a one-output function with settings.
macro_rules! forms_set {
    (
        $plain:ident, $with:ident, $u:ident, $prop:ident, $core:ident, $n:literal,
        [$($a:ident),+], $names:expr, $ranges:expr
    ) => {
        #[doc = concat!("[`", stringify!($plain), "`] with the settings of the caller.\n\n# Errors\nAs the plain call; `BadSetting` when a setting is not valid.")]
        pub fn $with(settings: &Settings, $($a: f64),+) -> Result<f64, Error> {
            let c = consts(settings)?;
            Ok($core(&c, &[$($a),+])?.0)
        }

        #[doc = concat!("The form of [`", stringify!($plain), "`] with one [`Measured`] for each input.\n\n# Errors\n`UncertainError::Plain` as the plain call; `BadStdDev`; `Unavailable` when a derivative is not finite.\n\nThe result has a `near_limit` warning when an input plus or minus 2 standard deviations leaves its range.")]
        pub fn $u(settings: &Settings, $($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            let values = [$($a.value()),+];
            let std_devs = [$($a.std_dev()),+];
            Ok($prop(settings, &values, &std_devs, None)?.output)
        }

        #[doc = concat!("The low-level form of [`", stringify!($plain), "`]: correlated inputs, the full gradient, and the standard deviations of the settings in the variance.\n\n# Errors\nAs the `_u` form; `BadCorrelation`.")]
        pub fn $prop(
            settings: &Settings,
            values: &[f64; $n],
            std_devs: &[f64; $n],
            correlation: Option<&[[f64; $n]; $n]>,
        ) -> Result<Propagated<f64, $n>, UncertainError> {
            let c = consts(settings)?;
            let (value, gradient, part) = $core(&c, values)?;
            propagate(value, gradient, values, std_devs, correlation, &$ranges, &$names, set_var(&c, &part))
        }
    };
}

/// Ionization fraction `x` of one kind of atom that loses one electron (derived; Saha equation).
///
/// `S = 2 g (2 pi m_e k T / h^2)^(3/2) exp(-chi / (k T))` with `g = Z_ion / Z_atom`, and
/// `x^2 / (1 - x^2) = S k T / p`, so `x = sqrt(A / (1 + A))` with `A = S k T / p`. The sum is made with
/// logarithms, so a low temperature gives a small number and not 0 too early.
///
/// Arguments: `temperature` in K, `pressure` in Pa (the total pressure of atoms, ions and electrons),
/// `ionization_energy_ev` in eV, `partition_ratio` (no unit). Each is above 0. The result is in (0, 1).
///
/// Air is a mixture and its electrons at entry come mostly from the reaction N + O -> NO+ + e, not from
/// this equation; the value for air is an order of magnitude only.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let x = ricemath_edl::plasma::ionization_fraction(8000.0, 10000.0, 14.534, 2.25).unwrap();
/// assert!((x - 0.007743172230369).abs() < 1e-12);
/// ```
pub fn ionization_fraction(
    temperature: f64,
    pressure: f64,
    ionization_energy_ev: f64,
    partition_ratio: f64,
) -> Result<f64, Error> {
    ionization_fraction_with(
        &Settings::DEFAULT,
        temperature,
        pressure,
        ionization_energy_ev,
        partition_ratio,
    )
}

forms_set!(
    ionization_fraction,
    ionization_fraction_with,
    ionization_fraction_u,
    ionization_fraction_propagate,
    ion_core,
    4,
    [temperature, pressure, ionization_energy_ev, partition_ratio],
    ION_NAMES,
    ION_RANGES
);

/// Electron density `n_e = x / (1 + x) p / (k T)` in 1/m^3 (derived; Saha equation, see [`ionization_fraction`]).
///
/// `x` is the ionization fraction. Air is a mixture and its electrons at entry come mostly from the reaction
/// N + O -> NO+ + e, so this value is an order of magnitude for air.
///
/// Arguments as [`ionization_fraction`].
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let n = ricemath_edl::plasma::electron_density(8000.0, 10000.0, 14.534, 2.25).unwrap();
/// assert!((n / 6.956580023392e20 - 1.0).abs() < 1e-9);
/// ```
pub fn electron_density(
    temperature: f64,
    pressure: f64,
    ionization_energy_ev: f64,
    partition_ratio: f64,
) -> Result<f64, Error> {
    electron_density_with(
        &Settings::DEFAULT,
        temperature,
        pressure,
        ionization_energy_ev,
        partition_ratio,
    )
}

forms_set!(
    electron_density,
    electron_density_with,
    electron_density_u,
    electron_density_propagate,
    dens_core,
    4,
    [temperature, pressure, ionization_energy_ev, partition_ratio],
    ION_NAMES,
    ION_RANGES
);

// ---------------------------------------------------------------------------------------------
// Plasma frequency and critical density
// ---------------------------------------------------------------------------------------------

fn pf_core(c: &Consts, v: &[f64; 1]) -> Result<Core<1>, Error> {
    let [n] = *v;
    check(n, NON_NEGATIVE, "electron_density")?;
    let [eps0, me, qe, ..] = c.v;
    let f = finite(
        libm::sqrt(n * qe * qe / (eps0 * me)) / TWO_PI,
        "electron_density",
    )?;
    let dn = if n == 0.0 {
        f64::INFINITY
    } else {
        f / (2.0 * n)
    };
    let mut gs = [0.0; NSET];
    gs[EPS0] = -f / (2.0 * eps0);
    gs[ME] = -f / (2.0 * me);
    gs[QE] = f / qe;
    Ok((f, [dn], gs))
}

const PF_RANGES: [Interval; 1] = [NON_NEGATIVE];

/// Plasma frequency `sqrt(n e^2 / (eps_0 m_e)) / (2 pi)` in Hz (derived; electrons only).
///
/// `electron_density` in 1/m^3, at least 0. The derivative with respect to the density is not finite at 0:
/// the `_u` form then gives `Unavailable` when the density has a standard deviation above 0.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let f = ricemath_edl::plasma::plasma_frequency(1e18).unwrap();
/// assert!((f / 8978662811.33 - 1.0).abs() < 1e-9);
/// ```
pub fn plasma_frequency(electron_density: f64) -> Result<f64, Error> {
    plasma_frequency_with(&Settings::DEFAULT, electron_density)
}

forms_set!(
    plasma_frequency,
    plasma_frequency_with,
    plasma_frequency_u,
    plasma_frequency_propagate,
    pf_core,
    1,
    [electron_density],
    ["electron_density"],
    PF_RANGES
);

fn crit_core(c: &Consts, v: &[f64; 1]) -> Result<Core<1>, Error> {
    let [f] = *v;
    check(f, POSITIVE, "frequency")?;
    let [eps0, me, qe, ..] = c.v;
    let w = TWO_PI * f;
    let n = finite(eps0 * me * w * w / (qe * qe), "frequency")?;
    let mut gs = [0.0; NSET];
    gs[EPS0] = n / eps0;
    gs[ME] = n / me;
    gs[QE] = -2.0 * n / qe;
    Ok((n, [2.0 * n / f], gs))
}

/// Critical electron density `eps_0 m_e (2 pi f)^2 / e^2` in 1/m^3: the density whose plasma frequency is `f`
/// (derived; the inverse of [`plasma_frequency`]).
///
/// `frequency` in Hz, above 0. A radio wave of frequency `f` does not pass a layer with a higher density.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// // GPS L1
/// let n = ricemath_edl::plasma::critical_electron_density(1575.42e6).unwrap();
/// assert!((n / 3.07871427045e16 - 1.0).abs() < 1e-9);
/// ```
pub fn critical_electron_density(frequency: f64) -> Result<f64, Error> {
    critical_electron_density_with(&Settings::DEFAULT, frequency)
}

forms_set!(
    critical_electron_density,
    critical_electron_density_with,
    critical_electron_density_u,
    critical_electron_density_propagate,
    crit_core,
    1,
    [frequency],
    ["frequency"],
    [POSITIVE]
);

// ---------------------------------------------------------------------------------------------
// Debye length
// ---------------------------------------------------------------------------------------------

fn debye_core(c: &Consts, v: &[f64; 2]) -> Result<Core<2>, Error> {
    let [temp, n] = *v;
    check(temp, POSITIVE, "temperature")?;
    check(n, POSITIVE, "electron_density")?;
    let [eps0, _, qe, k, ..] = c.v;
    let l = finite(
        libm::sqrt(eps0 * k * temp / (n * qe * qe)),
        "electron_density",
    )?;
    let mut gs = [0.0; NSET];
    gs[EPS0] = l / (2.0 * eps0);
    gs[KB] = l / (2.0 * k);
    gs[QE] = -l / qe;
    Ok((l, [l / (2.0 * temp), -l / (2.0 * n)], gs))
}

/// Debye length `sqrt(eps_0 k T / (n e^2))` in m (derived; electrons only).
///
/// `temperature` in K and `electron_density` in 1/m^3, both above 0.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let l = ricemath_edl::plasma::debye_length(6000.0, 1e18).unwrap();
/// assert!((l / 5.34541265986e-6 - 1.0).abs() < 1e-9);
/// ```
pub fn debye_length(temperature: f64, electron_density: f64) -> Result<f64, Error> {
    debye_length_with(&Settings::DEFAULT, temperature, electron_density)
}

forms_set!(
    debye_length,
    debye_length_with,
    debye_length_u,
    debye_length_propagate,
    debye_core,
    2,
    [temperature, electron_density],
    ["temperature", "electron_density"],
    [POSITIVE; 2]
);

// ---------------------------------------------------------------------------------------------
// Refractive index of a cold plasma
// ---------------------------------------------------------------------------------------------

/// The complex index with its partials (real part first): `[re, im]`, partials of each with respect to
/// density, frequency and collision frequency, and with respect to the settings.
struct Index {
    re: f64,
    im: f64,
    d_re: [f64; 3],
    d_im: [f64; 3],
    s_re: [f64; NSET],
    s_im: [f64; NSET],
}

fn index_core(c: &Consts, v: &[f64; 3]) -> Result<Index, Error> {
    let [n, f, nu] = *v;
    check(n, NON_NEGATIVE, "electron_density")?;
    check(f, POSITIVE, "frequency")?;
    check(nu, NON_NEGATIVE, "collision_frequency")?;
    let [eps0, me, qe, ..] = c.v;
    let q = qe * qe / (eps0 * me);
    let w = TWO_PI * f;
    let d = w * w + nu * nu;
    let qn = q * n / d;
    // eps = a + i b with a = 1 - w_p^2 / D and b = -(nu / w) w_p^2 / D.
    let a = 1.0 - qn;
    let b = -(nu / w) * qn;
    finite(a, "electron_density")?;
    finite(b, "electron_density")?;
    let m = libm::hypot(a, b);
    // s = sqrt(eps) with the real part at least 0; the small part is a quotient, with no subtraction.
    let (re, im) = if m == 0.0 {
        (0.0, 0.0)
    } else if a >= 0.0 {
        let r = libm::sqrt(0.5 * (m + a));
        (r, b / (2.0 * r))
    } else {
        let i = libm::sqrt(0.5 * (m - a));
        (libm::fabs(b) / (2.0 * i), libm::copysign(i, b))
    };
    let im = im + 0.0;
    // ds = d eps conj(s) / (2 |eps|), since |s|^2 = |eps|.
    let ds = |da: f64, db: f64| -> (f64, f64) {
        (
            (da * re + db * im) / (2.0 * m),
            (db * re - da * im) / (2.0 * m),
        )
    };
    // Partials of a and b.
    let d2 = d * d;
    let (da_n, db_n) = (-q / d, -(nu / w) * q / d);
    let dd_f = 2.0 * w * TWO_PI;
    let da_f = q * n / d2 * dd_f;
    let db_f = TWO_PI * nu * q * n * (d + 2.0 * w * w) / sq(w * d);
    let da_nu = q * n * 2.0 * nu / d2;
    let db_nu = -q * n * (w * w - nu * nu) / (w * d2);
    let (rn, in_) = ds(da_n, db_n);
    let (rf, if_) = ds(da_f, db_f);
    let (rnu, inu) = ds(da_nu, db_nu);
    // Settings enter only through q = e^2 / (eps_0 m_e); d eps / d q = (a - 1, b) / q.
    let (rq, iq) = ds((a - 1.0) / q, b / q);
    let mut s_re = [0.0; NSET];
    let mut s_im = [0.0; NSET];
    s_re[EPS0] = -rq * q / eps0;
    s_im[EPS0] = -iq * q / eps0;
    s_re[ME] = -rq * q / me;
    s_im[ME] = -iq * q / me;
    s_re[QE] = 2.0 * rq * q / qe;
    s_im[QE] = 2.0 * iq * q / qe;
    Ok(Index {
        re,
        im,
        d_re: [rn, rf, rnu],
        d_im: [in_, if_, inu],
        s_re,
        s_im,
    })
}

const IDX_RANGES: [Interval; 3] = [NON_NEGATIVE, POSITIVE, NON_NEGATIVE];
const IDX_NAMES: [&str; 3] = ["electron_density", "frequency", "collision_frequency"];

/// Refractive index `n = sqrt(eps)` of a cold plasma without a magnetic field (derived), as `(real, imaginary)`.
///
/// With `w = 2 pi f`, `D = w^2 + nu^2` and the plasma angular frequency `w_p`:
/// `eps = 1 - w_p^2 / D - i (nu / w) w_p^2 / D`. The root has a real part at least 0, so the imaginary part is
/// at most 0 (a wave that loses power). The small part is found as a quotient, with no loss of digits.
/// For density 0 the index is 1.
///
/// `electron_density` in 1/m^3 (at least 0), `frequency` in Hz (above 0), `collision_frequency` in 1/s (at
/// least 0).
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let (re, im) = ricemath_edl::plasma::plasma_refractive_index(1e17, 2.2875e9, 1e9).unwrap();
/// assert!((re - 0.072684149781).abs() < 1e-11 && (im + 0.733826130715).abs() < 1e-11);
/// ```
pub fn plasma_refractive_index(
    electron_density: f64,
    frequency: f64,
    collision_frequency: f64,
) -> Result<(f64, f64), Error> {
    plasma_refractive_index_with(
        &Settings::DEFAULT,
        electron_density,
        frequency,
        collision_frequency,
    )
}

/// [`plasma_refractive_index`] with the settings of the caller.
///
/// # Errors
/// As the plain call; `BadSetting`.
pub fn plasma_refractive_index_with(
    settings: &Settings,
    electron_density: f64,
    frequency: f64,
    collision_frequency: f64,
) -> Result<(f64, f64), Error> {
    let c = consts(settings)?;
    let i = index_core(&c, &[electron_density, frequency, collision_frequency])?;
    Ok((i.re, i.im))
}

/// The form of [`plasma_refractive_index`] with one [`Measured`] for each input; it returns the real and the
/// imaginary part.
///
/// # Errors
/// `UncertainError::Plain` as the plain call; `BadStdDev`; `Unavailable` when a derivative is not finite
/// (for example at the cut-off without collisions, where `eps` is 0).
pub fn plasma_refractive_index_u(
    settings: &Settings,
    electron_density: Measured<f64>,
    frequency: Measured<f64>,
    collision_frequency: Measured<f64>,
) -> Result<(Uncertain<f64>, Uncertain<f64>), UncertainError> {
    let values = [
        electron_density.value(),
        frequency.value(),
        collision_frequency.value(),
    ];
    let std_devs = [
        electron_density.std_dev(),
        frequency.std_dev(),
        collision_frequency.std_dev(),
    ];
    let [re, im] = plasma_refractive_index_propagate(settings, &values, &std_devs, None)?;
    Ok((re.output, im.output))
}

/// The low-level form of [`plasma_refractive_index`]: the result for the real part and for the imaginary part,
/// each with its gradient `[d/d density, d/d frequency, d/d collision_frequency]`.
///
/// # Errors
/// As [`plasma_refractive_index_u`]; `BadCorrelation`.
pub fn plasma_refractive_index_propagate(
    settings: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<[Propagated<f64, 3>; 2], UncertainError> {
    let c = consts(settings)?;
    let i = index_core(&c, values)?;
    let re = propagate(
        i.re,
        i.d_re,
        values,
        std_devs,
        correlation,
        &IDX_RANGES,
        &IDX_NAMES,
        set_var(&c, &i.s_re),
    )?;
    let im = propagate(
        i.im,
        i.d_im,
        values,
        std_devs,
        correlation,
        &IDX_RANGES,
        &IDX_NAMES,
        set_var(&c, &i.s_im),
    )?;
    Ok([re, im])
}

// ---------------------------------------------------------------------------------------------
// Attenuation
// ---------------------------------------------------------------------------------------------

fn att_core(c: &Consts, v: &[f64; 3]) -> Result<Core<3>, Error> {
    let i = index_core(c, v)?;
    let c0 = c.v[C0];
    let w = TWO_PI * v[1];
    // The imaginary part is at most 0, so |Im n| = -Im n.
    let k = DB_PER_NEPER * w / c0;
    let att = finite(-k * i.im, "electron_density")?;
    let mut g = [0.0; 3];
    for j in 0..3 {
        g[j] = -k * i.d_im[j];
    }
    g[1] += att / v[1];
    let mut gs = [0.0; NSET];
    for j in 0..NSET {
        gs[j] = -k * i.s_im[j];
    }
    gs[C0] = -att / c0;
    Ok((att, g, gs))
}

fn layer_core(c: &Consts, v: &[f64; 4]) -> Result<Core<4>, Error> {
    let [n, f, nu, thickness] = *v;
    check(thickness, NON_NEGATIVE, "thickness")?;
    let (att, g, gs) = att_core(c, &[n, f, nu])?;
    let total = finite(att * thickness, "thickness")?;
    let mut gs4 = [0.0; NSET];
    for j in 0..NSET {
        gs4[j] = gs[j] * thickness;
    }
    Ok((
        total,
        [g[0] * thickness, g[1] * thickness, g[2] * thickness, att],
        gs4,
    ))
}

/// Power attenuation of a wave in a cold plasma, `20 log10(e) (w / c) |Im n|` in dB/m (derived).
///
/// `w = 2 pi f`; the index is that of [`plasma_refractive_index`]. Without collisions the attenuation is 0
/// above the plasma frequency (the wave passes) and is large below it (the wave does not enter).
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let a = ricemath_edl::plasma::plasma_attenuation_db_per_m(1e17, 2.2875e9, 1e9).unwrap();
/// assert!((a / 305.581984931 - 1.0).abs() < 1e-9);
/// ```
pub fn plasma_attenuation_db_per_m(
    electron_density: f64,
    frequency: f64,
    collision_frequency: f64,
) -> Result<f64, Error> {
    plasma_attenuation_db_per_m_with(
        &Settings::DEFAULT,
        electron_density,
        frequency,
        collision_frequency,
    )
}

forms_set!(
    plasma_attenuation_db_per_m,
    plasma_attenuation_db_per_m_with,
    plasma_attenuation_db_per_m_u,
    plasma_attenuation_db_per_m_propagate,
    att_core,
    3,
    [electron_density, frequency, collision_frequency],
    IDX_NAMES,
    IDX_RANGES
);

const LAYER_RANGES: [Interval; 4] = [NON_NEGATIVE, POSITIVE, NON_NEGATIVE, NON_NEGATIVE];

/// Attenuation of a wave that crosses a layer of constant density, in dB: `thickness` times
/// [`plasma_attenuation_db_per_m`] (derived).
///
/// There is no reflection at the edges of the layer: only the loss inside it is counted. A real layer with a
/// sharp edge also reflects part of the power, so this value is a lower bound of the loss of the signal.
/// `thickness` in m, at least 0.
///
/// # Errors
/// `OutOfRange`; `NotFinite`.
///
/// ```
/// let a = ricemath_edl::plasma::layer_attenuation_db(1e17, 2.2875e9, 1e9, 0.1).unwrap();
/// assert!((a / 30.5581984931 - 1.0).abs() < 1e-9);
/// ```
pub fn layer_attenuation_db(
    electron_density: f64,
    frequency: f64,
    collision_frequency: f64,
    thickness: f64,
) -> Result<f64, Error> {
    layer_attenuation_db_with(
        &Settings::DEFAULT,
        electron_density,
        frequency,
        collision_frequency,
        thickness,
    )
}

forms_set!(
    layer_attenuation_db,
    layer_attenuation_db_with,
    layer_attenuation_db_u,
    layer_attenuation_db_propagate,
    layer_core,
    4,
    [electron_density, frequency, collision_frequency, thickness],
    [
        "electron_density",
        "frequency",
        "collision_frequency",
        "thickness"
    ],
    LAYER_RANGES
);

// ---------------------------------------------------------------------------------------------
// Blackout
// ---------------------------------------------------------------------------------------------

/// True when the radio frequency is below the plasma frequency: the wave does not pass (derived).
///
/// `electron_density` in 1/m^3 (at least 0) and `frequency` in Hz (above 0). A wave at exactly the plasma
/// frequency is not blacked out. Examples of frequencies (not settings): GPS L1 1575.42 MHz, GPS L2
/// 1227.60 MHz, S band 2.2 GHz. The result is a flag: this function has the forms `name` and `name_with` only.
///
/// # Errors
/// `OutOfRange`.
///
/// ```
/// assert!(ricemath_edl::plasma::is_blacked_out(1e17, 1575.42e6).unwrap());
/// assert!(!ricemath_edl::plasma::is_blacked_out(1e15, 1575.42e6).unwrap());
/// ```
pub fn is_blacked_out(electron_density: f64, frequency: f64) -> Result<bool, Error> {
    is_blacked_out_with(&Settings::DEFAULT, electron_density, frequency)
}

/// [`is_blacked_out`] with the settings of the caller.
///
/// # Errors
/// As the plain call; `BadSetting`.
pub fn is_blacked_out_with(
    settings: &Settings,
    electron_density: f64,
    frequency: f64,
) -> Result<bool, Error> {
    check(frequency, POSITIVE, "frequency")?;
    let fp = plasma_frequency_with(settings, electron_density)?;
    Ok(frequency < fp)
}
