//! Tests of the `_u` and `_propagate` exports: the reference files through the exports (bits of the
//! Rust call), each warning, each case that is not available, exact inputs, and the table against the
//! public functions of the crate.
#![expect(
    clippy::undocumented_unsafe_blocks,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "each call is a plain call of an exported C function with pointers of locals; a test stops on a wrong reference row; test rows are indexed by their own positions; one test walks all the rows"
)]

use ricemath_edl::heating::{SUTTON_GRAVES_MARS, VENUS_RADIATIVE};
use ricemath_edl::{Settings, Uncertain, Warning, WarningKind, entry, heating, parachute, plasma};
use ricemath_edl_capi::forms::*;
use ricemath_edl_capi::*;
use std::fs;

fn detail() -> RmEdlDetail {
    RmEdlDetail {
        kind: 0,
        argument: core::ptr::null(),
        argument_len: 0,
        reason: core::ptr::null(),
        reason_len: 0,
        line: 0,
        start: 0,
        end: 0,
    }
}

fn empty() -> RmEdlUncertain {
    RmEdlUncertain {
        value: f64::from_bits(0x7ff8_dead_beef_0001),
        std_dev: 0.0,
        warning_kind: -1,
        warning_input: core::ptr::null(),
        warning_input_len: 0,
    }
}

fn data(file: &str) -> Vec<(String, Vec<f64>)> {
    let text = fs::read_to_string(format!(
        "{}/../tests/data/{file}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    text.lines()
        .filter(|l| !l.starts_with("check_"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let x = c[1]
                .split(',')
                .filter(|x| !x.is_empty())
                .map(|x| x.parse().unwrap_or(f64::NAN))
                .collect();
            (c[0].to_owned(), x)
        })
        .collect()
}

fn all_rows() -> Vec<(String, Vec<f64>)> {
    [
        "entry_dynamics.tsv",
        "heating.tsv",
        "parachute.tsv",
        "plasma.tsv",
    ]
    .iter()
    .flat_map(|f| data(f))
    .collect()
}

/// Replays each fixture row of `$name` through the exports and the Rust `_propagate` call: the bits of
/// the value, the standard deviation and the gradient are equal; the `_u` export has the same bits;
/// an exact input (standard deviation 0) gives the bits of the Rust call (settings add their own part).
macro_rules! form {
    ($rows:expr, $name:literal, $n:literal, [$($cl:expr),*], [$($rl:expr),*], $exp_u:ident, $exp_p:ident, $rust_p:path) => {{
        let mut seen = 0;
        for (name, x) in $rows.iter().filter(|r| r.0 == $name) {
            seen += 1;
            let x: [f64; $n] = x[..$n].try_into().unwrap();
            for sd in [1.0e-3, 0.0] {
                let sds = [sd * x.iter().map(|v| v.abs()).fold(1.0, f64::min); $n];
                let want = $rust_p($($rl,)* &x, &sds, None).unwrap();
                let mut out = empty();
                let mut grad = [0.0; $n];
                let mut d = detail();
                let st = unsafe {
                    $exp_p($($cl,)* x.as_ptr(), sds.as_ptr(), core::ptr::null(), &raw mut out, grad.as_mut_ptr(), &raw mut d)
                };
                assert_eq!(st, RM_EDL_OK, "{name}");
                assert_eq!(out.value.to_bits(), want.output.value.to_bits(), "{name}");
                assert_eq!(out.std_dev.to_bits(), want.output.std_dev.to_bits(), "{name}");
                for i in 0..$n {
                    assert_eq!(grad[i].to_bits(), want.gradient[i].to_bits(), "{name}");
                }
                let m: Vec<RmEdlMeasured> = (0..$n).map(|i| RmEdlMeasured { value: x[i], std_dev: sds[i] }).collect();
                let mut u = empty();
                let st = unsafe { $exp_u($($cl,)* m.as_ptr(), &raw mut u, &raw mut d) };
                assert_eq!(st, RM_EDL_OK, "{name}");
                assert_eq!(u.value.to_bits(), out.value.to_bits());
                assert_eq!(u.std_dev.to_bits(), out.std_dev.to_bits());
            }
        }
        assert!(seen > 0, "no row for {}", $name);
    }};
}

#[test]
fn reference_rows_through_the_exports() {
    let rows = all_rows();
    let st = Settings::DEFAULT;
    let sp: *const Settings = &raw const st;
    let k = b"sutton_graves_mars";
    form!(
        rows,
        "ballistic_coefficient",
        3,
        [],
        [],
        rm_edl_entry_ballistic_coefficient_u,
        rm_edl_entry_ballistic_coefficient_propagate,
        entry::ballistic_coefficient_propagate
    );
    form!(
        rows,
        "ballistic_entry_speed",
        5,
        [],
        [],
        rm_edl_entry_ballistic_entry_speed_u,
        rm_edl_entry_ballistic_entry_speed_propagate,
        entry::ballistic_entry_speed_propagate
    );
    form!(
        rows,
        "ballistic_peak_deceleration",
        3,
        [],
        [],
        rm_edl_entry_ballistic_peak_deceleration_u,
        rm_edl_entry_ballistic_peak_deceleration_propagate,
        entry::ballistic_peak_deceleration_propagate
    );
    form!(
        rows,
        "ballistic_peak_density",
        3,
        [],
        [],
        rm_edl_entry_ballistic_peak_density_u,
        rm_edl_entry_ballistic_peak_density_propagate,
        entry::ballistic_peak_density_propagate
    );
    form!(
        rows,
        "ballistic_peak_speed",
        1,
        [],
        [],
        rm_edl_entry_ballistic_peak_speed_u,
        rm_edl_entry_ballistic_peak_speed_propagate,
        entry::ballistic_peak_speed_propagate
    );
    form!(
        rows,
        "glide_speed",
        6,
        [],
        [],
        rm_edl_entry_glide_speed_u,
        rm_edl_entry_glide_speed_propagate,
        entry::glide_speed_propagate
    );
    form!(
        rows,
        "glide_range",
        4,
        [],
        [],
        rm_edl_entry_glide_range_u,
        rm_edl_entry_glide_range_propagate,
        entry::glide_range_propagate
    );
    form!(
        rows,
        "newtonian_velocity_gradient",
        4,
        [],
        [],
        rm_edl_heating_newtonian_velocity_gradient_u,
        rm_edl_heating_newtonian_velocity_gradient_propagate,
        heating::newtonian_velocity_gradient_propagate
    );
    form!(
        rows,
        "ablated_mass_per_area",
        2,
        [],
        [],
        rm_edl_heating_ablated_mass_per_area_u,
        rm_edl_heating_ablated_mass_per_area_propagate,
        heating::ablated_mass_per_area_propagate
    );
    form!(
        rows,
        "recession_depth",
        3,
        [],
        [],
        rm_edl_heating_recession_depth_u,
        rm_edl_heating_recession_depth_propagate,
        heating::recession_depth_propagate
    );
    form!(
        rows,
        "shock_standoff_ratio",
        3,
        [],
        [],
        rm_edl_heating_shock_standoff_ratio_u,
        rm_edl_heating_shock_standoff_ratio_propagate,
        heating::shock_standoff_ratio_propagate
    );
    form!(
        rows,
        "radiative_equilibrium_temperature",
        2,
        [sp],
        [&st],
        rm_edl_heating_radiative_equilibrium_temperature_u,
        rm_edl_heating_radiative_equilibrium_temperature_propagate,
        heating::radiative_equilibrium_temperature_propagate
    );
    form!(
        rows,
        "convective_mars",
        3,
        [k.as_ptr(), k.len()],
        [&SUTTON_GRAVES_MARS],
        rm_edl_heating_convective_heat_flux_u,
        rm_edl_heating_convective_heat_flux_propagate,
        heating::convective_heat_flux_propagate
    );
    form!(
        rows,
        "descent_rate",
        4,
        [],
        [],
        rm_edl_parachute_descent_rate_u,
        rm_edl_parachute_descent_rate_propagate,
        parachute::descent_rate_propagate
    );
    form!(
        rows,
        "drag_area_for_rate",
        4,
        [],
        [],
        rm_edl_parachute_drag_area_for_rate_u,
        rm_edl_parachute_drag_area_for_rate_propagate,
        parachute::drag_area_for_rate_propagate
    );
    form!(
        rows,
        "canopy_diameter",
        2,
        [],
        [],
        rm_edl_parachute_canopy_diameter_u,
        rm_edl_parachute_canopy_diameter_propagate,
        parachute::canopy_diameter_propagate
    );
    form!(
        rows,
        "filling_time",
        3,
        [],
        [],
        rm_edl_parachute_filling_time_u,
        rm_edl_parachute_filling_time_propagate,
        parachute::filling_time_propagate
    );
    form!(
        rows,
        "opening_load",
        4,
        [],
        [],
        rm_edl_parachute_opening_load_u,
        rm_edl_parachute_opening_load_propagate,
        parachute::opening_load_propagate
    );
    form!(
        rows,
        "opening_load_g",
        5,
        [sp],
        [&st],
        rm_edl_parachute_opening_load_g_u,
        rm_edl_parachute_opening_load_g_propagate,
        parachute::opening_load_g_propagate
    );
    form!(
        rows,
        "ionization_fraction",
        4,
        [sp],
        [&st],
        rm_edl_plasma_ionization_fraction_u,
        rm_edl_plasma_ionization_fraction_propagate,
        plasma::ionization_fraction_propagate
    );
    form!(
        rows,
        "electron_density",
        4,
        [sp],
        [&st],
        rm_edl_plasma_electron_density_u,
        rm_edl_plasma_electron_density_propagate,
        plasma::electron_density_propagate
    );
    form!(
        rows,
        "plasma_frequency",
        1,
        [sp],
        [&st],
        rm_edl_plasma_plasma_frequency_u,
        rm_edl_plasma_plasma_frequency_propagate,
        plasma::plasma_frequency_propagate
    );
    form!(
        rows,
        "critical_electron_density",
        1,
        [sp],
        [&st],
        rm_edl_plasma_critical_electron_density_u,
        rm_edl_plasma_critical_electron_density_propagate,
        plasma::critical_electron_density_propagate
    );
    form!(
        rows,
        "debye_length",
        2,
        [sp],
        [&st],
        rm_edl_plasma_debye_length_u,
        rm_edl_plasma_debye_length_propagate,
        plasma::debye_length_propagate
    );
    form!(
        rows,
        "plasma_attenuation_db_per_m",
        3,
        [sp],
        [&st],
        rm_edl_plasma_plasma_attenuation_db_per_m_u,
        rm_edl_plasma_plasma_attenuation_db_per_m_propagate,
        plasma::plasma_attenuation_db_per_m_propagate
    );
    form!(
        rows,
        "layer_attenuation_db",
        4,
        [sp],
        [&st],
        rm_edl_plasma_layer_attenuation_db_u,
        rm_edl_plasma_layer_attenuation_db_propagate,
        plasma::layer_attenuation_db_propagate
    );
}

#[test]
fn exact_input_equals_the_plain_call() {
    let m = [
        RmEdlMeasured {
            value: 100.0,
            std_dev: 0.0,
        },
        RmEdlMeasured {
            value: 9.80665,
            std_dev: 0.0,
        },
        RmEdlMeasured {
            value: 1.225,
            std_dev: 0.0,
        },
        RmEdlMeasured {
            value: 40.0,
            std_dev: 0.0,
        },
    ];
    let mut out = empty();
    let mut d = detail();
    let st = unsafe { rm_edl_parachute_descent_rate_u(m.as_ptr(), &raw mut out, &raw mut d) };
    assert_eq!(st, RM_EDL_OK);
    let plain = parachute::descent_rate(100.0, 9.80665, 1.225, 40.0).unwrap();
    assert_eq!(out.value.to_bits(), plain.to_bits());
    assert_eq!(out.std_dev, 0.0);
    assert_eq!(out.warning_kind, RM_EDL_WARNING_NONE);
}

#[test]
fn correlation_and_gradient_buffer() {
    let v = [6.0e3, 100.0];
    let sd = [60.0, 1.0];
    let c = [1.0, 0.5, 0.5, 1.0];
    let rc = [[1.0, 0.5], [0.5, 1.0]];
    let want = heating::ablated_mass_per_area_propagate(&v, &sd, Some(&rc)).unwrap();
    let (mut out, mut g, mut d) = (empty(), [0.0; 2], detail());
    let st = unsafe {
        rm_edl_heating_ablated_mass_per_area_propagate(
            v.as_ptr(),
            sd.as_ptr(),
            c.as_ptr(),
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_OK);
    assert_eq!(out.std_dev.to_bits(), want.output.std_dev.to_bits());
    assert_eq!(g[1].to_bits(), want.gradient[1].to_bits());
    // a matrix that is not symmetric is an error; the outputs stay as they were
    let bad = [1.0, 0.5, 0.4, 1.0];
    let (mut out, mut g) = (empty(), [7.0; 2]);
    let st = unsafe {
        rm_edl_heating_ablated_mass_per_area_propagate(
            v.as_ptr(),
            sd.as_ptr(),
            bad.as_ptr(),
            &raw mut out,
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_BAD_CORRELATION);
    assert_eq!(d.kind, RM_EDL_BAD_CORRELATION);
    assert_eq!(out.warning_kind, -1);
    assert_eq!(g, [7.0; 2]);
}

#[test]
fn warning_near_limit_is_a_field() {
    let st = Settings::DEFAULT;
    let m = [RmEdlMeasured {
        value: 1e18,
        std_dev: 6e17,
    }];
    let (mut out, mut d) = (empty(), detail());
    let s = unsafe {
        rm_edl_plasma_plasma_frequency_u(&raw const st, m.as_ptr(), &raw mut out, &raw mut d)
    };
    assert_eq!(s, RM_EDL_OK);
    assert_eq!(out.warning_kind, RM_EDL_WARNING_NEAR_LIMIT);
    let name = unsafe { core::slice::from_raw_parts(out.warning_input, out.warning_input_len) };
    assert_eq!(name, b"electron_density");
}

#[test]
fn warning_outside_calibration_is_a_field() {
    let u = Uncertain {
        value: 1.0,
        std_dev: 0.1,
        warning: Some(Warning {
            kind: WarningKind::OutsideCalibration,
            input: "speed",
        }),
    };
    let r = RmEdlUncertain::from(u);
    assert_eq!(r.warning_kind, RM_EDL_WARNING_OUTSIDE_CALIBRATION);
    assert_eq!(r.warning_input_len, 5);
}

#[test]
fn unavailable_has_its_own_status_and_reason() {
    let st = Settings::DEFAULT;
    let m = [RmEdlMeasured {
        value: 0.0,
        std_dev: 1e10,
    }];
    let (mut out, mut d) = (empty(), detail());
    let s = unsafe {
        rm_edl_plasma_plasma_frequency_u(&raw const st, m.as_ptr(), &raw mut out, &raw mut d)
    };
    assert_eq!(s, RM_EDL_UNAVAILABLE);
    assert_eq!(d.kind, RM_EDL_UNAVAILABLE);
    assert!(d.reason_len > 0);
    assert_eq!(out.warning_kind, -1, "output unchanged");
    // the Venus set: a tiny standard deviation of the speed makes the step too large
    let kv = VENUS_RADIATIVE.key.as_bytes();
    let m = [
        RmEdlMeasured {
            value: 1e-3,
            std_dev: 0.0,
        },
        RmEdlMeasured {
            value: 10028.0,
            std_dev: 1e-4,
        },
        RmEdlMeasured {
            value: 0.3,
            std_dev: 0.0,
        },
    ];
    let s = unsafe {
        rm_edl_heating_radiative_heat_flux_venus_u(
            kv.as_ptr(),
            kv.len(),
            m.as_ptr(),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(s, RM_EDL_UNAVAILABLE);
}

#[test]
fn bad_arguments() {
    let mut d = detail();
    let m = [RmEdlMeasured {
        value: 1.0,
        std_dev: -1.0,
    }];
    let mut out = empty();
    let st = Settings::DEFAULT;
    let s = unsafe {
        rm_edl_plasma_plasma_frequency_u(&raw const st, m.as_ptr(), &raw mut out, &raw mut d)
    };
    assert_eq!(s, RM_EDL_BAD_STD_DEV);
    let s = unsafe {
        rm_edl_plasma_plasma_frequency_u(core::ptr::null(), m.as_ptr(), &raw mut out, &raw mut d)
    };
    assert_eq!(s, RM_EDL_NULL_POINTER);
    let k = b"no_such_set";
    let s = unsafe {
        rm_edl_heating_convective_heat_flux_u(
            k.as_ptr(),
            k.len(),
            m.as_ptr(),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(s, RM_EDL_CONFIG_UNKNOWN_SET);
    let s = unsafe {
        rm_edl_heating_convective_heat_flux_propagate(
            k.as_ptr(),
            k.len(),
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s, RM_EDL_NULL_POINTER);
}

#[test]
fn two_outputs_of_the_refractive_index() {
    let st = Settings::DEFAULT;
    let x = [1e18, 1e10, 1e9];
    let sd = [1e16, 0.0, 1e7];
    let want = plasma::plasma_refractive_index_propagate(&st, &x, &sd, None).unwrap();
    let (mut out, mut g, mut d) = ([empty(), empty()], [0.0; 6], detail());
    let s = unsafe {
        rm_edl_plasma_plasma_refractive_index_propagate(
            &raw const st,
            x.as_ptr(),
            sd.as_ptr(),
            core::ptr::null(),
            out.as_mut_ptr(),
            g.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(s, RM_EDL_OK);
    assert_eq!(out[0].value.to_bits(), want[0].output.value.to_bits());
    assert_eq!(out[1].std_dev.to_bits(), want[1].output.std_dev.to_bits());
    assert_eq!(g[3].to_bits(), want[1].gradient[0].to_bits());
}

/// The table has a row for each `_u` and `_propagate` function of the crate, and the converse.
#[test]
fn table_equals_the_public_functions() {
    let mut found: Vec<String> = Vec::new();
    for module in ["entry", "heating", "parachute", "plasma"] {
        let text = fs::read_to_string(format!("{}/../src/{module}.rs", env!("CARGO_MANIFEST_DIR")))
            .unwrap();
        let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
        // the names of the macro rows have the form `name_u,` and `name_propagate,`
        let mut names: Vec<String> = Vec::new();
        for w in flat.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            if let Some(b) = w.strip_suffix("_propagate").filter(|b| !b.is_empty()) {
                if flat.contains(&format!("fn {w}(")) || flat.contains(&format!("{w},")) {
                    names.push(b.to_owned());
                }
            }
        }
        names.sort();
        names.dedup();
        for n in names {
            found.push(format!("{module}.{n}"));
        }
    }
    found.sort();
    let mut table: Vec<String> = FORMS.iter().map(|s| (*s).to_owned()).collect();
    table.sort();
    assert_eq!(table, found);
}
