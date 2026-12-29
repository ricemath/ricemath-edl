//! Native bits of the reference rows. Each plain call of `ricemath-edl-capi` is made with the inputs
//! of `tests/data/*.tsv` and its status and result bits are written to
//! `target/wasm-native-bits.tsv`. `wasm/tests/replay.mjs` reads that file and compares the bits of
//! the WebAssembly calls with no tolerance.
//!
//! Columns: file, row (index among the non-empty, non-comment rows of the file, from 0), function,
//! status, and the result as 16 hex digits of the bits, `NaN` for a NaN, or `-` when the status is
//! not 0.
#![expect(
    clippy::multiple_unsafe_ops_per_block,
    clippy::borrow_as_ptr,
    clippy::expect_used,
    clippy::panic,
    reason = "the helper calls the C functions with raw pointers and stops on a wrong reference row"
)]

use core::fmt::Write as _;
use ricemath_edl_capi::{
    RmEdlDetail, rm_edl_heating_ablated_mass_per_area, rm_edl_heating_newtonian_velocity_gradient,
    rm_edl_heating_radiative_equilibrium_temperature, rm_edl_heating_recession_depth,
    rm_edl_heating_shock_standoff_ratio, rm_edl_parachute_canopy_diameter,
    rm_edl_parachute_descent_rate, rm_edl_parachute_drag_area_for_rate,
    rm_edl_parachute_filling_time, rm_edl_parachute_opening_load, rm_edl_parachute_opening_load_g,
    rm_edl_plasma_critical_electron_density, rm_edl_plasma_debye_length,
    rm_edl_plasma_electron_density, rm_edl_plasma_ionization_fraction,
    rm_edl_plasma_layer_attenuation_db, rm_edl_plasma_plasma_attenuation_db_per_m,
    rm_edl_plasma_plasma_frequency,
};
use std::path::Path;

const FILES: [&str; 4] = ["entry_dynamics", "parachute", "heating", "plasma"];

/// The inputs of a call as a fixed array, read from the comma list of a row; a row with another
/// count of inputs is a failure.
fn arity<const N: usize>(text: &str) -> [f64; N] {
    let a: Vec<f64> = text
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("a number of a reference row"))
        .collect();
    a.try_into()
        .unwrap_or_else(|_| panic!("expected {N} inputs, got {text}"))
}

/// Makes the plain call of `file` and `name` natively. `None` when the table has no such call.
fn native(file: &str, name: &str, a: &str, out: *mut f64, det: *mut RmEdlDetail) -> Option<i32> {
    // SAFETY: `out` and `det` are valid for the write of one `f64` and one `RmEdlDetail`, as the
    // caller makes them; each function below is an exported C function of the same crate.
    let code = unsafe {
        match (file, name) {
            ("heating", "ablated_mass_per_area") => {
                let [x0, x1] = arity::<2>(a);
                rm_edl_heating_ablated_mass_per_area(x0, x1, out, det)
            }
            ("heating", "newtonian_velocity_gradient") => {
                let [x0, x1, x2, x3] = arity::<4>(a);
                rm_edl_heating_newtonian_velocity_gradient(x0, x1, x2, x3, out, det)
            }
            ("heating", "radiative_equilibrium_temperature") => {
                let [x0, x1] = arity::<2>(a);
                rm_edl_heating_radiative_equilibrium_temperature(x0, x1, out, det)
            }
            ("heating", "recession_depth") => {
                let [x0, x1, x2] = arity::<3>(a);
                rm_edl_heating_recession_depth(x0, x1, x2, out, det)
            }
            ("heating", "shock_standoff_ratio") => {
                let [x0, x1, x2] = arity::<3>(a);
                rm_edl_heating_shock_standoff_ratio(x0, x1, x2, out, det)
            }
            ("plasma", "electron_density") => {
                let [x0, x1, x2, x3] = arity::<4>(a);
                rm_edl_plasma_electron_density(x0, x1, x2, x3, out, det)
            }
            ("plasma", "debye_length") => {
                let [x0, x1] = arity::<2>(a);
                rm_edl_plasma_debye_length(x0, x1, out, det)
            }
            ("plasma", "critical_electron_density") => {
                let [x0] = arity::<1>(a);
                rm_edl_plasma_critical_electron_density(x0, out, det)
            }
            ("plasma", "ionization_fraction") => {
                let [x0, x1, x2, x3] = arity::<4>(a);
                rm_edl_plasma_ionization_fraction(x0, x1, x2, x3, out, det)
            }
            ("plasma", "layer_attenuation_db") => {
                let [x0, x1, x2, x3] = arity::<4>(a);
                rm_edl_plasma_layer_attenuation_db(x0, x1, x2, x3, out, det)
            }
            ("plasma", "plasma_attenuation_db_per_m") => {
                let [x0, x1, x2] = arity::<3>(a);
                rm_edl_plasma_plasma_attenuation_db_per_m(x0, x1, x2, out, det)
            }
            ("plasma", "plasma_frequency") => {
                let [x0] = arity::<1>(a);
                rm_edl_plasma_plasma_frequency(x0, out, det)
            }
            ("parachute", "canopy_diameter") => {
                let [x0, x1] = arity::<2>(a);
                rm_edl_parachute_canopy_diameter(x0, x1, out, det)
            }
            ("parachute", "descent_rate") => {
                let [x0, x1, x2, x3] = arity::<4>(a);
                rm_edl_parachute_descent_rate(x0, x1, x2, x3, out, det)
            }
            ("parachute", "drag_area_for_rate") => {
                let [x0, x1, x2, x3] = arity::<4>(a);
                rm_edl_parachute_drag_area_for_rate(x0, x1, x2, x3, out, det)
            }
            ("parachute", "filling_time") => {
                let [x0, x1, x2] = arity::<3>(a);
                rm_edl_parachute_filling_time(x0, x1, x2, out, det)
            }
            ("parachute", "opening_load") => {
                let [x0, x1, x2, x3] = arity::<4>(a);
                rm_edl_parachute_opening_load(x0, x1, x2, x3, out, det)
            }
            ("parachute", "opening_load_g") => {
                let [x0, x1, x2, x3, x4] = arity::<5>(a);
                rm_edl_parachute_opening_load_g(x0, x1, x2, x3, x4, out, det)
            }
            _ => return None,
        }
    };
    Some(code)
}

#[test]
fn native_bits_of_reference_rows() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut text = String::from("# file\trow\tfunction\tstatus\tbits\n");
    let mut written = 0usize;
    for file in FILES {
        let path = root.join("tests/data").join(format!("{file}.tsv"));
        let data = std::fs::read_to_string(&path).expect("reference file");
        let rows = data
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'));
        for (row, line) in rows.enumerate() {
            let cols: Vec<&str> = line.split('\t').collect();
            let name = cols[0];
            if name.starts_with("check_") {
                continue;
            }
            let mut out = 0.0f64;
            let mut det = RmEdlDetail {
                kind: 0,
                argument: core::ptr::null(),
                argument_len: 0,
                reason: core::ptr::null(),
                reason_len: 0,
                line: 0,
                start: 0,
                end: 0,
            };
            let Some(status) = native(file, name, cols[1], &mut out, &mut det) else {
                continue;
            };
            let bits = if status != 0 {
                "-".to_string()
            } else if out.is_nan() {
                "NaN".to_string()
            } else {
                format!("{:016x}", out.to_bits())
            };
            writeln!(text, "{file}\t{row}\t{name}\t{status}\t{bits}").expect("text");
            written += 1;
        }
    }
    assert!(written >= 8, "native rows written: {written}");
    std::fs::create_dir_all(root.join("target")).expect("target folder");
    std::fs::write(root.join("target/wasm-native-bits.tsv"), text).expect("native bits file");
}
