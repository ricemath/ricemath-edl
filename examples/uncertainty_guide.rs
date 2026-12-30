//! The examples of docs/guide/numbers-with-an-uncertainty.md; the gate compares the output with the page.

use std::io::Write;

use ricemath_edl::Measured;
use ricemath_edl::parachute::{canopy_diameter, canopy_diameter_u};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout().lock();
    let plain = canopy_diameter(10.0, 1.5)?;
    writeln!(out, "plain: {plain}")?;
    let with = canopy_diameter_u(Measured::new(10.0, 0.5)?, Measured::new(1.5, 0.0)?)?;
    writeln!(out, "uncertain: {with}")?;
    let exact = canopy_diameter_u(Measured::exact(10.0), Measured::exact(1.5))?;
    writeln!(out, "exact inputs: {exact}")?;
    Ok(())
}
