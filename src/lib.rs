//! Formulas for atmospheric entry, heating, radio blackout and parachute descent with settable constants and uncertainty.
//!
//! This library holds the short formulas for entry, descent and landing: ballistic and lifting entry, peak deceleration, stagnation-point heating, heat shield
//! estimates, plasma and radio blackout, parachute size and opening load, and wind drift.
//!
//! Three rules make it different from code that is written again for each paper:
//!
//! 1. A function holds only the form of a formula. Each number that a paper measured, fitted or chose is a
//!    setting with a citation, and the caller can change it.
//! 2. Each number is measured (a value and a standard deviation) or exact, and each result can carry its
//!    standard deviation.
//! 3. The library is `no_std`, does not allocate memory and has one dependency (`libm`).
//!
//! Add `ricemath-edl = "0.1.0"` to `Cargo.toml` for the default build. For a system without the standard
//! library, use `ricemath-edl = { version = "0.1.0", default-features = false }`. The `std` feature adds
//! `std::error::Error` implementations for the error types; the mathematics is the same without it. The opt-in
//! `simd` feature enables SIMD kernels for batch calls, with the same result bits as the scalar functions.
//!
//! Status: in development. The first functions are not yet in this version.
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

// All transcendental mathematics of this library goes through `libm`.
use libm as _;

pub mod batch;
pub mod config;
pub mod entry;
pub mod error;
pub mod exact;
pub mod heating;
pub mod parachute;
pub mod plasma;
pub mod settings;
pub mod uncertain;

pub use config::{ConfigError, ConfigErrorKind};
pub use error::Error;
pub use settings::{Constants, SettingInfo, Settings, named_set_value};
pub use uncertain::{
    Budget, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    WarningKind, linear_from_log10, log10_from_linear,
};
