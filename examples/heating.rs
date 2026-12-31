//! Stagnation-point heating of a capsule with the Sutton-Graves relation for Mars and the wall temperature.
#![expect(
    clippy::print_stdout,
    reason = "the worked example must print its calculated results to standard output"
)]

use ricemath_edl::heating::{
    SUTTON_GRAVES_MARS, convective_heat_flux, convective_heat_flux_u,
    radiative_equilibrium_temperature_u,
};
use ricemath_edl::{Measured, Settings};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let q = convective_heat_flux(2.0e-3, 5000.0, 0.8, &SUTTON_GRAVES_MARS)?;
    println!("convective heat flux: {q:.0} W/m^2");
    let u = convective_heat_flux_u(
        &SUTTON_GRAVES_MARS,
        Measured::new(2.0e-3, 2.0e-4)?,
        Measured::new(5000.0, 50.0)?,
        Measured::new(0.8, 0.01)?,
    )?;
    println!("with uncertainty: {u}");
    let t = radiative_equilibrium_temperature_u(
        &Settings::DEFAULT,
        Measured::new(u.value, u.std_dev)?,
        Measured::new(0.85, 0.05)?,
    )?;
    println!("radiative equilibrium temperature: {t} K");
    Ok(())
}
