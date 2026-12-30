//! The examples of docs/guide/numbers-with-an-uncertainty.md; the gate compares the output with the page.
#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "an example prints and stops on a wrong input"
)]

use ricemath_edl::Measured;
use ricemath_edl::parachute::{canopy_diameter, canopy_diameter_u};

fn main() {
    let plain = canopy_diameter(10.0, 1.5).unwrap();
    println!("plain: {plain}");
    let with = canopy_diameter_u(
        Measured::new(10.0, 0.5).unwrap(),
        Measured::new(1.5, 0.0).unwrap(),
    )
    .unwrap();
    println!("uncertain: {with}");
    let exact = canopy_diameter_u(Measured::exact(10.0), Measured::exact(1.5)).unwrap();
    println!("exact inputs: {exact}");
}
