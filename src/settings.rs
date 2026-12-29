//! Settings and cited constants (`spec/settings.md` sections 1, 2 and 5).
//!
//! The values of the named set are the lines of `spec/constants.tsv`.
#![expect(
    clippy::indexing_slicing,
    reason = "table rows are indexed by their own positions"
)]
#![expect(
    clippy::unreadable_literal,
    reason = "literals are written as generated"
)]

use crate::config::{ConfigError, ConfigErrorKind, Spec};
use crate::uncertain::Measured;

/// The physical and astronomical constants, in SI units. Each is finite and above 0.
///
/// ```
/// use ricemath_edl::Constants;
/// let c = Constants::CODATA2022_IAU2015;
/// assert_eq!(c.speed_of_light.value(), 299_792_458.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constants {
    /// Key of the set.
    pub key: &'static str,
    /// Citation of the set.
    pub citation: &'static str,
    /// Newtonian constant of gravitation, m^3 kg^-1 s^-2.
    pub gravitational_constant: Measured<f64>,
    /// Speed of light, m s^-1.
    pub speed_of_light: Measured<f64>,
    /// Planck constant, J s.
    pub planck_constant: Measured<f64>,
    /// Boltzmann constant, J K^-1.
    pub boltzmann_constant: Measured<f64>,
    /// Elementary charge, C.
    pub elementary_charge: Measured<f64>,
    /// Stefan-Boltzmann constant, W m^-2 K^-4.
    pub stefan_boltzmann_constant: Measured<f64>,
    /// Proton mass, kg.
    pub proton_mass: Measured<f64>,
    /// Electron mass, kg.
    pub electron_mass: Measured<f64>,
    /// Atomic mass constant, kg.
    pub atomic_mass_constant: Measured<f64>,
    /// Thomson cross section, m^2.
    pub thomson_cross_section: Measured<f64>,
    /// Nominal solar mass parameter, m^3 s^-2.
    pub solar_mass_parameter: Measured<f64>,
    /// Nominal solar luminosity, W.
    pub solar_luminosity: Measured<f64>,
    /// Nominal solar radius, m.
    pub solar_radius: Measured<f64>,
    /// Zero point luminosity of the bolometric magnitude scale, W.
    pub bolometric_zero_point_luminosity: Measured<f64>,
    /// Astronomical unit, m.
    pub astronomical_unit: Measured<f64>,
    /// Parsec, m.
    pub parsec: Measured<f64>,
    /// Julian year, s.
    pub julian_year: Measured<f64>,
}

const fn m(value: f64, std_dev: f64) -> Measured<f64> {
    Measured::known(value, std_dev)
}

impl Constants {
    /// CODATA 2022 with the nominal values of IAU 2015 Resolution B3 (named set `codata2022_iau2015`).
    ///
    /// ```
    /// assert_eq!(ricemath_edl::Constants::CODATA2022_IAU2015.key, "codata2022_iau2015");
    /// ```
    pub const CODATA2022_IAU2015: Self = Self {
        key: "codata2022_iau2015",
        citation: "CODATA 2022, arXiv:2409.03787 (Tables XXXII, XXXIII); IAU 2015 B3, arXiv:1605.09788 (Table 1, Section 5); IAU 2015 B2, arXiv:1510.06262 (Eq. 1); IAU 2012 B2, arXiv:1510.07674 (Endnote 4); arXiv:1409.7583 (list of time units); read: direct",
        gravitational_constant: m(6.67430e-11, 0.00015e-11),
        speed_of_light: m(299792458.0, 0.0),
        planck_constant: m(6.62607015e-34, 0.0),
        boltzmann_constant: m(1.380649e-23, 0.0),
        elementary_charge: m(1.602176634e-19, 0.0),
        stefan_boltzmann_constant: m(5.6703744191844294e-08, 0.0),
        proton_mass: m(1.67262192595e-27, 0.00000000052e-27),
        electron_mass: m(9.1093837139e-31, 0.0000000028e-31),
        atomic_mass_constant: m(1.66053906892e-27, 0.00000000052e-27),
        thomson_cross_section: m(6.6524587051e-29, 0.0000000062e-29),
        solar_mass_parameter: m(1.3271244e20, 0.0),
        solar_luminosity: m(3.828e26, 0.0),
        solar_radius: m(6.957e8, 0.0),
        bolometric_zero_point_luminosity: m(3.0128e28, 0.0),
        astronomical_unit: m(149597870700.0, 0.0),
        parsec: m(3.085677581491367e+16, 0.0),
        julian_year: m(31557600.0, 0.0),
    };

    /// Keys of the named sets.
    pub const KEYS: &'static [&'static str] = &["codata2022_iau2015"];

    /// Finds a named set.
    ///
    /// ```
    /// use ricemath_edl::Constants;
    /// assert!(Constants::by_key("codata2022_iau2015").is_some());
    /// assert!(Constants::by_key("none").is_none());
    /// ```
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        if key == Self::CODATA2022_IAU2015.key {
            Some(Self::CODATA2022_IAU2015)
        } else {
            None
        }
    }

    /// The solar mass in kilograms: `solar_mass_parameter / gravitational_constant`, with the standard deviation that follows.
    ///
    /// ```
    /// let m = ricemath_edl::Constants::CODATA2022_IAU2015.solar_mass();
    /// assert!((m.value() / 1.98841e30 - 1.0).abs() < 1e-4);
    /// ```
    #[must_use]
    pub fn solar_mass(&self) -> Measured<f64> {
        let gm = self.solar_mass_parameter;
        let g = self.gravitational_constant;
        let value = gm.value() / g.value();
        let rel_gm = gm.std_dev() / gm.value();
        let rel_g = g.std_dev() / g.value();
        Measured::known(value, value * libm::sqrt(rel_gm * rel_gm + rel_g * rel_g))
    }
}

/// The settings of the library. Every field is public.
///
/// ```
/// use ricemath_edl::Settings;
/// let mut s = Settings::DEFAULT;
/// s.constants.speed_of_light = ricemath_edl::Measured::exact(3.0e8);
/// assert_ne!(s, Settings::DEFAULT);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// The constants of physics and astronomy.
    pub constants: Constants,
    /// Standard gravity, m s^-2: exact by definition; only for a deceleration in g.
    pub standard_gravity: Measured<f64>,
    /// Vacuum permittivity, F m^-1 (CODATA 2022); only the plasma functions use it.
    pub vacuum_permittivity: Measured<f64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// One line of `spec/settings.tsv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingInfo {
    /// The key.
    pub key: &'static str,
    /// The unit (`-` when none).
    pub unit: &'static str,
    /// Citation of the default.
    pub citation: &'static str,
    /// Locator in the citation.
    pub locator: &'static str,
    /// True when the default is exact.
    pub exact: bool,
    /// What the setting is.
    pub text: &'static str,
}

const INFO: &[SettingInfo] = &[
    SettingInfo {
        key: "constants",
        unit: "-",
        citation: "spec/constants.tsv",
        locator: "-",
        exact: false,
        text: "The physical and astronomical constants. Each constant is finite and above 0.",
    },
    SettingInfo {
        key: "standard_gravity",
        unit: "m s^-2",
        citation: "CGPM 1901 (3rd General Conference on Weights and Measures), standard acceleration of gravity; read: none",
        locator: "missing",
        exact: true,
        text: "Standard gravity. It is exact by definition and above 0. Only a deceleration in g uses it.",
    },
    SettingInfo {
        key: "vacuum_permittivity",
        unit: "F m^-1",
        citation: "CODATA 2022 (Mohr, Newell, Taylor, Tiesinga 2024), arXiv:2409.03787; same document as spec/constants.tsv; read: none",
        locator: "missing",
        exact: false,
        text: "Vacuum permittivity (electric constant). It is finite and above 0. Only the plasma functions use it.",
    },
];

/// The range of a numeric setting.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Range {
    pub min: f64,
    pub max: f64,
    pub min_open: bool,
}

impl Range {
    pub(crate) fn contains(&self, v: f64) -> bool {
        v.is_finite()
            && (v > self.min || (!self.min_open && v.to_bits() == self.min.to_bits()))
            && v <= self.max
    }
}

/// How a key reads and writes its field.
pub(crate) enum Access {
    Num {
        get: fn(&Settings) -> Measured<f64>,
        set: fn(&mut Settings, Measured<f64>),
        range: Range,
    },
    Set {
        select: fn(&mut Settings, &str) -> bool,
    },
}

/// One entry of the table of keys: a later task adds a setting with one entry.
pub(crate) struct Entry {
    pub key: &'static str,
    pub access: Access,
}

const POSITIVE: Range = Range {
    min: 0.0,
    max: f64::MAX,
    min_open: true,
};

macro_rules! constant_entry {
    ($f:ident) => {
        Entry {
            key: concat!("constants.", stringify!($f)),
            access: Access::Num {
                get: |s| s.constants.$f,
                set: |s, v| s.constants.$f = v,
                range: POSITIVE,
            },
        }
    };
}

pub(crate) static TABLE: &[Entry] = &[
    Entry {
        key: "constants",
        access: Access::Set {
            select: |s, k| match Constants::by_key(k) {
                Some(c) => {
                    s.constants = c;
                    true
                }
                None => false,
            },
        },
    },
    constant_entry!(gravitational_constant),
    constant_entry!(speed_of_light),
    constant_entry!(planck_constant),
    constant_entry!(boltzmann_constant),
    constant_entry!(elementary_charge),
    constant_entry!(stefan_boltzmann_constant),
    constant_entry!(proton_mass),
    constant_entry!(electron_mass),
    constant_entry!(atomic_mass_constant),
    constant_entry!(thomson_cross_section),
    constant_entry!(solar_mass_parameter),
    constant_entry!(solar_luminosity),
    constant_entry!(solar_radius),
    constant_entry!(bolometric_zero_point_luminosity),
    constant_entry!(astronomical_unit),
    constant_entry!(parsec),
    constant_entry!(julian_year),
    Entry {
        key: "standard_gravity",
        access: Access::Num {
            get: |s| s.standard_gravity,
            set: |s, v| s.standard_gravity = v,
            range: POSITIVE,
        },
    },
    Entry {
        key: "vacuum_permittivity",
        access: Access::Num {
            get: |s| s.vacuum_permittivity,
            set: |s, v| s.vacuum_permittivity = v,
            range: POSITIVE,
        },
    },
];

/// What a key names: a set, the value of a number, or its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Select,
    Value,
    Sd,
}

/// Finds the table entry of a key text.
pub(crate) fn resolve(spec: Spec<'_>) -> Option<(usize, Kind)> {
    for (i, e) in TABLE.iter().enumerate() {
        if spec.matches(e.key) {
            let kind = match e.access {
                Access::Set { .. } => Kind::Select,
                Access::Num { .. } => Kind::Value,
            };
            return Some((i, kind));
        }
    }
    let stripped = spec.strip_sd()?;
    for (i, e) in TABLE.iter().enumerate() {
        if matches!(e.access, Access::Num { .. }) && stripped.matches(e.key) {
            return Some((i, Kind::Sd));
        }
    }
    None
}

fn error(kind: ConfigErrorKind) -> ConfigError {
    ConfigError::new(kind, 0, 0, 0)
}

impl Settings {
    /// The default settings: every constant of `codata2022_iau2015`.
    ///
    /// ```
    /// assert_eq!(ricemath_edl::Settings::DEFAULT.constants.key, "codata2022_iau2015");
    /// ```
    pub const DEFAULT: Self = Self {
        constants: Constants::CODATA2022_IAU2015,
        standard_gravity: m(9.80665, 0.0),
        vacuum_permittivity: m(8.8541878188e-12, 0.0000000014e-12),
    };

    /// One entry for each numeric field and set field, in the order of `spec/settings.tsv`.
    ///
    /// ```
    /// assert_eq!(ricemath_edl::Settings::info()[0].key, "constants");
    /// ```
    #[must_use]
    pub fn info() -> &'static [SettingInfo] {
        INFO
    }

    /// Reads a number by key. The key `name_sd` gives the standard deviation of `name` as `value`.
    ///
    /// ```
    /// let s = ricemath_edl::Settings::DEFAULT;
    /// assert_eq!(s.get("constants.speed_of_light").unwrap().value(), 299_792_458.0);
    /// assert!(s.get("constants.nothing").is_none());
    /// ```
    #[must_use]
    pub fn get(&self, key: &str) -> Option<Measured<f64>> {
        let (i, kind) = resolve(Spec::Plain(key))?;
        match (&TABLE[i].access, kind) {
            (Access::Num { get, .. }, Kind::Value) => Some(get(self)),
            (Access::Num { get, .. }, Kind::Sd) => Some(Measured::known(get(self).std_dev(), 0.0)),
            _ => None,
        }
    }

    /// Sets a number by key. For `name_sd`, the value of `value` is the standard deviation.
    ///
    /// # Errors
    /// `UnknownKey`, `OutOfRange` or `NegativeStdDev`; the settings stay as they were.
    ///
    /// ```
    /// use ricemath_edl::{Measured, Settings};
    /// let mut s = Settings::DEFAULT;
    /// s.set("constants.speed_of_light", Measured::exact(3.0e8)).unwrap();
    /// assert!(s.set("constants.speed_of_light", Measured::exact(-1.0)).is_err());
    /// ```
    pub fn set(&mut self, key: &str, value: Measured<f64>) -> Result<(), ConfigError> {
        let (i, kind) = resolve(Spec::Plain(key)).ok_or(error(ConfigErrorKind::UnknownKey))?;
        let Access::Num { get, set, range } = &TABLE[i].access else {
            return Err(error(ConfigErrorKind::UnknownKey));
        };
        match kind {
            Kind::Value => {
                if !range.contains(value.value()) {
                    return Err(error(ConfigErrorKind::OutOfRange));
                }
                set(self, value);
            }
            Kind::Sd => {
                let sd = value.value();
                if !sd.is_finite() || sd < 0.0 {
                    return Err(error(ConfigErrorKind::NegativeStdDev));
                }
                let current = get(self);
                set(self, Measured::known(current.value(), sd));
            }
            Kind::Select => return Err(error(ConfigErrorKind::UnknownKey)),
        }
        Ok(())
    }

    /// Sets a number by key to the fraction `num/den`, with a standard deviation of 0.
    ///
    /// # Errors
    /// `BadNumber` when `fraction` refuses the fraction; else as [`Settings::set`].
    ///
    /// ```
    /// let mut s = ricemath_edl::Settings::DEFAULT;
    /// s.set_fraction("constants.gravitational_constant", 1, 3).unwrap();
    /// assert_eq!(s.get("constants.gravitational_constant").unwrap().value(), 1.0 / 3.0);
    /// ```
    pub fn set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError> {
        let v = crate::exact::fraction(num, den).ok_or(error(ConfigErrorKind::BadNumber))?;
        self.set(key, Measured::exact(v))
    }

    /// Selects a named set for a set field.
    ///
    /// # Errors
    /// `UnknownKey` when `key` is not a set field; `UnknownSet` when `set_key` is not a set of that field.
    ///
    /// ```
    /// let mut s = ricemath_edl::Settings::DEFAULT;
    /// s.set_named("constants", "codata2022_iau2015").unwrap();
    /// assert!(s.set_named("constants", "other").is_err());
    /// ```
    pub fn set_named(&mut self, key: &str, set_key: &str) -> Result<(), ConfigError> {
        match resolve(Spec::Plain(key)) {
            Some((i, Kind::Select)) => {
                let Access::Set { select } = &TABLE[i].access else {
                    return Err(error(ConfigErrorKind::UnknownKey));
                };
                if select(self, set_key) {
                    Ok(())
                } else {
                    Err(error(ConfigErrorKind::UnknownSet))
                }
            }
            _ => Err(error(ConfigErrorKind::UnknownKey)),
        }
    }

    /// Checks that each value is finite and in its range, and each standard deviation is valid.
    ///
    /// # Errors
    /// `OutOfRange` or `NegativeStdDev`.
    ///
    /// ```
    /// assert!(ricemath_edl::Settings::DEFAULT.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<(), ConfigError> {
        for e in TABLE {
            if let Access::Num { get, range, .. } = &e.access {
                let v = get(self);
                if !range.contains(v.value()) {
                    return Err(error(ConfigErrorKind::OutOfRange));
                }
                if !v.std_dev().is_finite() || v.std_dev() < 0.0 {
                    return Err(error(ConfigErrorKind::NegativeStdDev));
                }
            }
        }
        Ok(())
    }
}

/// One coefficient of a named set of any kind.
///
/// ```
/// let v = ricemath_edl::named_set_value("codata2022_iau2015", "speed_of_light").unwrap();
/// assert_eq!(v.value(), 299_792_458.0);
/// ```
#[must_use]
pub fn named_set_value(set_key: &str, coefficient: &str) -> Option<Measured<f64>> {
    if Constants::by_key(set_key).is_none() {
        return crate::heating::named_set_value(set_key, coefficient);
    }
    let settings = Settings {
        constants: Constants::by_key(set_key)?,
        ..Settings::DEFAULT
    };
    for e in TABLE {
        if let Some(name) = e.key.strip_prefix("constants.") {
            if name == coefficient {
                if let Access::Num { get, .. } = &e.access {
                    return Some(get(&settings));
                }
            }
        }
    }
    None
}
