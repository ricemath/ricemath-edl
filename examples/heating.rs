//! Stagnation-point heating of a capsule with the Sutton-Graves relation for Mars and the wall temperature.
#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "an example prints and stops on a wrong input"
)]

use ricemath_edl::heating::{
    SUTTON_GRAVES_MARS, convective_heat_flux, convective_heat_flux_u,
    radiative_equilibrium_temperature_u,
};
use ricemath_edl::{Measured, Settings};

fn main() {
    let q = convective_heat_flux(2.0e-3, 5000.0, 0.8, &SUTTON_GRAVES_MARS).unwrap();
    println!("convective heat flux: {q:.0} W/m^2");
    let u = convective_heat_flux_u(
        &SUTTON_GRAVES_MARS,
        Measured::new(2.0e-3, 2.0e-4).unwrap(),
        Measured::new(5000.0, 50.0).unwrap(),
        Measured::new(0.8, 0.01).unwrap(),
    )
    .unwrap();
    println!("with uncertainty: {u}");
    let t = radiative_equilibrium_temperature_u(
        &Settings::DEFAULT,
        Measured::new(u.value, u.std_dev).unwrap(),
        Measured::new(0.85, 0.05).unwrap(),
    )
    .unwrap();
    println!("radiative equilibrium temperature: {t} K");
}
