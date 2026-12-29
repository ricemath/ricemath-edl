//! Tests of the C exports of the module `heating`: the reference file `tests/data/heating.tsv`
//! through the exports (bits of the Rust call), one invalid input for each function, and a
//! changed setting for the `_with` call.
#![expect(
    clippy::undocumented_unsafe_blocks,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    reason = "each call is a plain call of an exported C function with pointers of locals; a test stops on a wrong reference row; test rows are indexed by their own positions; one test walks all the rows"
)]

use ricemath_edl::{Measured, Settings, heating};
use ricemath_edl_capi::*;
use std::fs;

const KEY: &str = "tr_r376_air";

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

fn rows() -> Vec<(String, Vec<f64>)> {
    let text = fs::read_to_string(format!(
        "{}/../tests/data/heating.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    text.lines()
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let x = c[1]
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            (c[0].to_owned(), x)
        })
        .collect()
}

/// Runs an export that writes one double; returns the status and the value.
fn one(f: impl FnOnce(*mut f64, *mut RmEdlDetail) -> i32) -> (i32, f64) {
    let mut out = f64::from_bits(0x7ff8_dead_beef_0001);
    let mut d = detail();
    let st = f(&raw mut out, &raw mut d);
    if st != RM_EDL_OK {
        assert_eq!(d.kind, st);
        assert_eq!(
            out.to_bits(),
            0x7ff8_dead_beef_0001,
            "output changed on error"
        );
    }
    (st, out)
}

fn ok(f: impl FnOnce(*mut f64, *mut RmEdlDetail) -> i32) -> f64 {
    let (st, v) = one(f);
    assert_eq!(st, RM_EDL_OK);
    v
}

#[test]
fn reference_rows_match_rust_bits() {
    let mut seen = 0;
    for (name, x) in rows() {
        if name.starts_with("check_") {
            continue;
        }
        seen += 1;
        let (got, want) = match name.as_str() {
            "convective_mars" | "convective_air" => {
                let key = if name.ends_with("mars") {
                    "sutton_graves_mars"
                } else {
                    KEY
                };
                let set = heating::ConvectiveSet::by_key(key).unwrap();
                (
                    ok(|o, d| unsafe {
                        rm_edl_heating_convective_heat_flux(
                            x[0],
                            x[1],
                            x[2],
                            key.as_ptr(),
                            key.len(),
                            o,
                            d,
                        )
                    }),
                    heating::convective_heat_flux(x[0], x[1], x[2], &set).unwrap(),
                )
            }
            "convective_enthalpy_air" => (
                ok(|o, d| unsafe {
                    rm_edl_heating_convective_heat_flux_enthalpy(
                        x[0],
                        x[1],
                        x[2],
                        x[3],
                        KEY.as_ptr(),
                        KEY.len(),
                        o,
                        d,
                    )
                }),
                heating::convective_heat_flux_enthalpy(
                    x[0],
                    x[1],
                    x[2],
                    x[3],
                    &heating::TR_R376_AIR,
                )
                .unwrap(),
            ),
            "newtonian_velocity_gradient" => (
                ok(|o, d| unsafe {
                    rm_edl_heating_newtonian_velocity_gradient(x[0], x[1], x[2], x[3], o, d)
                }),
                heating::newtonian_velocity_gradient(x[0], x[1], x[2], x[3]).unwrap(),
            ),
            "fay_riddell" => {
                let want = heating::fay_riddell_heat_flux(
                    x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9],
                )
                .unwrap();
                let plain = ok(|o, d| unsafe {
                    rm_edl_heating_fay_riddell_heat_flux(
                        x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], o, d,
                    )
                });
                let k = "fay_riddell_1958";
                let with = ok(|o, d| unsafe {
                    rm_edl_heating_fay_riddell_heat_flux_with(
                        k.as_ptr(),
                        k.len(),
                        x[0],
                        x[1],
                        x[2],
                        x[3],
                        x[4],
                        x[5],
                        x[6],
                        x[7],
                        x[8],
                        x[9],
                        o,
                        d,
                    )
                });
                assert_eq!(with.to_bits(), want.to_bits());
                (plain, want)
            }
            "venus_high" | "venus_low" => {
                let want = heating::radiative_heat_flux_venus(x[0], x[1], x[2]).unwrap();
                let k = heating::VENUS_RADIATIVE.key;
                let with = ok(|o, d| unsafe {
                    rm_edl_heating_radiative_heat_flux_venus_with(
                        k.as_ptr(),
                        k.len(),
                        x[0],
                        x[1],
                        x[2],
                        o,
                        d,
                    )
                });
                assert_eq!(with.to_bits(), want.to_bits());
                (
                    ok(|o, d| unsafe {
                        rm_edl_heating_radiative_heat_flux_venus(x[0], x[1], x[2], o, d)
                    }),
                    want,
                )
            }
            "radiative_equilibrium_temperature" => {
                let want = heating::radiative_equilibrium_temperature(x[0], x[1]).unwrap();
                let s = Settings::DEFAULT;
                let with = ok(|o, d| unsafe {
                    rm_edl_heating_radiative_equilibrium_temperature_with(
                        &raw const s,
                        x[0],
                        x[1],
                        o,
                        d,
                    )
                });
                assert_eq!(with.to_bits(), want.to_bits());
                (
                    ok(|o, d| unsafe {
                        rm_edl_heating_radiative_equilibrium_temperature(x[0], x[1], o, d)
                    }),
                    want,
                )
            }
            "ablated_mass_per_area" => (
                ok(|o, d| unsafe { rm_edl_heating_ablated_mass_per_area(x[0], x[1], o, d) }),
                heating::ablated_mass_per_area(x[0], x[1]).unwrap(),
            ),
            "recession_depth" => (
                ok(|o, d| unsafe { rm_edl_heating_recession_depth(x[0], x[1], x[2], o, d) }),
                heating::recession_depth(x[0], x[1], x[2]).unwrap(),
            ),
            "shock_standoff_ratio" => (
                ok(|o, d| unsafe { rm_edl_heating_shock_standoff_ratio(x[0], x[1], x[2], o, d) }),
                heating::shock_standoff_ratio(x[0], x[1], x[2]).unwrap(),
            ),
            other => panic!("unknown row {other}"),
        };
        assert_eq!(got.to_bits(), want.to_bits(), "{name}");
    }
    assert_eq!(seen, 22);
}

#[test]
fn mixture_matches_rust() {
    let keys = ["tr_r376_co2", "tr_r376_n2"];
    let ptrs = [keys[0].as_ptr(), keys[1].as_ptr()];
    let lens = [keys[0].len(), keys[1].len()];
    let fr = [0.3, 0.7];
    let mut m = RmEdlMeasured {
        value: 0.0,
        std_dev: 0.0,
    };
    let mut d = detail();
    let st = unsafe {
        rm_edl_heating_mixture_coefficient(
            ptrs.as_ptr(),
            lens.as_ptr(),
            fr.as_ptr(),
            2,
            &raw mut m,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_OK);
    let want =
        heating::mixture_coefficient(&[(heating::TR_R376_CO2, 0.3), (heating::TR_R376_N2, 0.7)])
            .unwrap();
    assert_eq!(m.value.to_bits(), want.value().to_bits());
    assert_eq!(m.std_dev.to_bits(), want.std_dev().to_bits());
    // Invalid: a mass fraction outside its range, an unknown key, a null output.
    let bad = [0.3, 0.9];
    let st = unsafe {
        rm_edl_heating_mixture_coefficient(
            ptrs.as_ptr(),
            lens.as_ptr(),
            bad.as_ptr(),
            2,
            &raw mut m,
            &raw mut d,
        )
    };
    assert_eq!(st, d.kind);
    assert_ne!(st, RM_EDL_OK);
    let nk = "nope";
    let p2 = [nk.as_ptr()];
    let l2 = [nk.len()];
    let one_f = [1.0];
    let st = unsafe {
        rm_edl_heating_mixture_coefficient(
            p2.as_ptr(),
            l2.as_ptr(),
            one_f.as_ptr(),
            1,
            &raw mut m,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_CONFIG_UNKNOWN_SET);
    let st = unsafe {
        rm_edl_heating_mixture_coefficient(
            ptrs.as_ptr(),
            lens.as_ptr(),
            fr.as_ptr(),
            2,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_NULL_POINTER);
}

#[test]
fn one_invalid_input_for_each_function() {
    let nan = f64::NAN;
    let bad = |st: i32| assert!(st == RM_EDL_OUT_OF_RANGE || st == RM_EDL_NOT_FINITE, "{st}");
    bad(one(|o, d| unsafe {
        rm_edl_heating_convective_heat_flux(-1.0, 5e3, 1.0, KEY.as_ptr(), KEY.len(), o, d)
    })
    .0);
    assert_eq!(
        one(|o, d| unsafe {
            rm_edl_heating_convective_heat_flux(1e-3, 5e3, 1.0, b"nope".as_ptr(), 4, o, d)
        })
        .0,
        RM_EDL_CONFIG_UNKNOWN_SET
    );
    bad(one(|o, d| unsafe {
        rm_edl_heating_convective_heat_flux_enthalpy(
            nan,
            1.0,
            1e7,
            0.0,
            KEY.as_ptr(),
            KEY.len(),
            o,
            d,
        )
    })
    .0);
    bad(one(|o, d| unsafe {
        rm_edl_heating_newtonian_velocity_gradient(0.0, 2e5, 1e3, 0.1, o, d)
    })
    .0);
    bad(one(|o, d| unsafe {
        rm_edl_heating_fay_riddell_heat_flux(
            -0.01, 1e-4, 1.0, 1e-4, 2e7, 1e6, 1e7, 0.71, 1.4, 5e3, o, d,
        )
    })
    .0);
    assert_eq!(
        one(|o, d| unsafe {
            rm_edl_heating_fay_riddell_heat_flux_with(
                b"x".as_ptr(),
                1,
                0.01,
                1e-4,
                1.0,
                1e-4,
                2e7,
                1e6,
                1e7,
                0.71,
                1.4,
                5e3,
                o,
                d,
            )
        })
        .0,
        RM_EDL_CONFIG_UNKNOWN_SET
    );
    // Outside 12000 m/s.
    bad(
        one(|o, d| unsafe { rm_edl_heating_radiative_heat_flux_venus(2e-3, 13000.0, 0.5, o, d) }).0,
    );
    assert_eq!(
        one(|o, d| unsafe {
            rm_edl_heating_radiative_heat_flux_venus_with(
                b"x".as_ptr(),
                1,
                2e-3,
                11000.0,
                0.5,
                o,
                d,
            )
        })
        .0,
        RM_EDL_CONFIG_UNKNOWN_SET
    );
    bad(one(|o, d| unsafe { rm_edl_heating_radiative_equilibrium_temperature(1e6, 0.0, o, d) }).0);
    assert_eq!(
        one(|o, d| unsafe {
            rm_edl_heating_radiative_equilibrium_temperature_with(
                core::ptr::null(),
                1e6,
                0.85,
                o,
                d,
            )
        })
        .0,
        RM_EDL_NULL_POINTER
    );
    bad(one(|o, d| unsafe { rm_edl_heating_ablated_mass_per_area(1e7, 0.0, o, d) }).0);
    bad(one(|o, d| unsafe { rm_edl_heating_recession_depth(1e7, 1e6, -1.0, o, d) }).0);
    bad(one(|o, d| unsafe { rm_edl_heating_shock_standoff_ratio(0.5, 0.78, 1.0, o, d) }).0);
    // A null output pointer.
    let mut d = detail();
    assert_eq!(
        unsafe {
            rm_edl_heating_shock_standoff_ratio(2.0, 0.78, 1.0, core::ptr::null_mut(), &raw mut d)
        },
        RM_EDL_NULL_POINTER
    );
}

#[test]
fn changed_setting_changes_the_with_result_as_in_rust() {
    let mut s = Settings::DEFAULT;
    let sigma = s.get("constants.stefan_boltzmann_constant").unwrap();
    s.set(
        "constants.stefan_boltzmann_constant",
        Measured::exact(sigma.value() * 2.0),
    )
    .unwrap();
    let want = heating::radiative_equilibrium_temperature_with(&s, 1e6, 0.85).unwrap();
    let base = heating::radiative_equilibrium_temperature(1e6, 0.85).unwrap();
    assert_ne!(want.to_bits(), base.to_bits());
    let got = ok(|o, d| unsafe {
        rm_edl_heating_radiative_equilibrium_temperature_with(&raw const s, 1e6, 0.85, o, d)
    });
    assert_eq!(got.to_bits(), want.to_bits());
}
