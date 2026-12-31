//! Tests of the C exports of the modules `plasma` and `parachute`: the reference files
//! `tests/data/plasma.tsv` and `tests/data/parachute.tsv` through the exports (bits of the Rust
//! call), one invalid input for each function, and a changed setting for the `_with` calls.
#![expect(
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "tests call the exported C functions with pointers of locals and walk all the rows"
)]

use ricemath_edl::{Settings, parachute, plasma};
use ricemath_edl_capi::*;
use std::fs;

const SENTINEL: u64 = 0x7ff8_dead_beef_0001;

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

fn rows(file: &str) -> Vec<(String, String)> {
    let text = fs::read_to_string(format!(
        "{}/../tests/data/{file}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    text.lines()
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c[0].to_owned(), c[1].to_owned())
        })
        .collect()
}

fn nums(s: &str) -> Vec<f64> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|x| x.parse().unwrap())
        .collect()
}

/// Calls an export with one double output; returns the status and the value. On an error the
/// output must be unchanged and the detail kind must be the status.
fn one(f: impl FnOnce(*mut f64, *mut RmEdlDetail) -> i32) -> (i32, f64) {
    let mut out = f64::from_bits(SENTINEL);
    let mut d = detail();
    let st = f(&raw mut out, &raw mut d);
    if st != RM_EDL_OK {
        assert_eq!(d.kind, st);
        assert_eq!(out.to_bits(), SENTINEL, "output changed on error");
    }
    (st, out)
}

fn ok(f: impl FnOnce(*mut f64, *mut RmEdlDetail) -> i32) -> f64 {
    let (st, v) = one(f);
    assert_eq!(st, RM_EDL_OK);
    v
}

fn bad(f: impl FnOnce(*mut f64, *mut RmEdlDetail) -> i32) {
    assert_ne!(one(f).0, RM_EDL_OK);
}

fn block() -> Settings {
    let mut s = core::mem::MaybeUninit::<Settings>::uninit();
    let mut d = detail();
    // SAFETY: `s` is a writable, aligned block of the size of `Settings`.
    unsafe {
        assert_eq!(
            rm_edl_settings_default(s.as_mut_ptr(), &raw mut d),
            RM_EDL_OK
        );
        s.assume_init()
    }
}

fn set(s: &mut Settings, key: &str, v: f64) {
    let mut d = detail();
    // SAFETY: `s` is a settings block and `key` is readable text.
    let st = unsafe { rm_edl_settings_set(s, key.as_ptr(), key.len(), v, 0.0, &raw mut d) };
    assert_eq!(st, RM_EDL_OK, "{key}");
}

#[test]
fn plasma_reference_rows_match_rust_bits() {
    let s = block();
    let mut seen = 0;
    for (name, xs) in rows("plasma.tsv") {
        if name.starts_with("check_") || name.starts_with("setting_") {
            continue;
        }
        let x = nums(&xs);
        seen += 1;
        let (got, with, want) = match name.as_str() {
            "ionization_fraction" => (
                ok(|o, d| unsafe {
                    rm_edl_plasma_ionization_fraction(x[0], x[1], x[2], x[3], o, d)
                }),
                ok(|o, d| unsafe {
                    rm_edl_plasma_ionization_fraction_with(
                        &raw const s,
                        x[0],
                        x[1],
                        x[2],
                        x[3],
                        o,
                        d,
                    )
                }),
                plasma::ionization_fraction(x[0], x[1], x[2], x[3]).unwrap(),
            ),
            "electron_density" => (
                ok(|o, d| unsafe { rm_edl_plasma_electron_density(x[0], x[1], x[2], x[3], o, d) }),
                ok(|o, d| unsafe {
                    rm_edl_plasma_electron_density_with(&raw const s, x[0], x[1], x[2], x[3], o, d)
                }),
                plasma::electron_density(x[0], x[1], x[2], x[3]).unwrap(),
            ),
            "plasma_frequency" => (
                ok(|o, d| unsafe { rm_edl_plasma_plasma_frequency(x[0], o, d) }),
                ok(|o, d| unsafe { rm_edl_plasma_plasma_frequency_with(&raw const s, x[0], o, d) }),
                plasma::plasma_frequency(x[0]).unwrap(),
            ),
            "critical_electron_density" => (
                ok(|o, d| unsafe { rm_edl_plasma_critical_electron_density(x[0], o, d) }),
                ok(|o, d| unsafe {
                    rm_edl_plasma_critical_electron_density_with(&raw const s, x[0], o, d)
                }),
                plasma::critical_electron_density(x[0]).unwrap(),
            ),
            "debye_length" => (
                ok(|o, d| unsafe { rm_edl_plasma_debye_length(x[0], x[1], o, d) }),
                ok(|o, d| unsafe {
                    rm_edl_plasma_debye_length_with(&raw const s, x[0], x[1], o, d)
                }),
                plasma::debye_length(x[0], x[1]).unwrap(),
            ),
            "plasma_attenuation_db_per_m" => (
                ok(|o, d| unsafe {
                    rm_edl_plasma_plasma_attenuation_db_per_m(x[0], x[1], x[2], o, d)
                }),
                ok(|o, d| unsafe {
                    rm_edl_plasma_plasma_attenuation_db_per_m_with(
                        &raw const s,
                        x[0],
                        x[1],
                        x[2],
                        o,
                        d,
                    )
                }),
                plasma::plasma_attenuation_db_per_m(x[0], x[1], x[2]).unwrap(),
            ),
            "layer_attenuation_db" => (
                ok(|o, d| unsafe {
                    rm_edl_plasma_layer_attenuation_db(x[0], x[1], x[2], x[3], o, d)
                }),
                ok(|o, d| unsafe {
                    rm_edl_plasma_layer_attenuation_db_with(
                        &raw const s,
                        x[0],
                        x[1],
                        x[2],
                        x[3],
                        o,
                        d,
                    )
                }),
                plasma::layer_attenuation_db(x[0], x[1], x[2], x[3]).unwrap(),
            ),
            "plasma_refractive_index_re" | "plasma_refractive_index_im" => {
                let re = name.ends_with("_re");
                let (r, i) = plasma::plasma_refractive_index(x[0], x[1], x[2]).unwrap();
                let (mut a, mut b, mut c, mut e) = (0.0, 0.0, 0.0, 0.0);
                let mut d = detail();
                // SAFETY: all pointers are valid for the call.
                unsafe {
                    assert_eq!(
                        rm_edl_plasma_plasma_refractive_index(
                            x[0], x[1], x[2], &raw mut a, &raw mut b, &raw mut d
                        ),
                        RM_EDL_OK
                    );
                    assert_eq!(
                        rm_edl_plasma_plasma_refractive_index_with(
                            &raw const s,
                            x[0],
                            x[1],
                            x[2],
                            &raw mut c,
                            &raw mut e,
                            &raw mut d
                        ),
                        RM_EDL_OK
                    );
                }
                if re { (a, c, r) } else { (b, e, i) }
            }
            other => panic!("unknown row {other}"),
        };
        assert_eq!(got.to_bits(), want.to_bits(), "{name}");
        assert_eq!(with.to_bits(), want.to_bits(), "{name} _with");
    }
    assert!(seen >= 20);
}

#[test]
fn plasma_blackout_matches_rust_and_flags() {
    let s = block();
    for (n, f) in [(1e17, 1575.42e6), (1e15, 1575.42e6)] {
        let want = i32::from(plasma::is_blacked_out(n, f).unwrap());
        let (mut a, mut b) = (-1, -1);
        let mut d = detail();
        // SAFETY: all pointers are valid for the call.
        unsafe {
            assert_eq!(
                rm_edl_plasma_is_blacked_out(n, f, &raw mut a, &raw mut d),
                RM_EDL_OK
            );
            assert_eq!(
                rm_edl_plasma_is_blacked_out_with(&raw const s, n, f, &raw mut b, &raw mut d),
                RM_EDL_OK
            );
        }
        assert_eq!((a, b), (want, want));
    }
    let mut a = 7;
    let mut d = detail();
    // SAFETY: all pointers are valid for the call.
    unsafe {
        assert_eq!(
            rm_edl_plasma_is_blacked_out(1e17, 0.0, &raw mut a, &raw mut d),
            RM_EDL_OUT_OF_RANGE
        );
        assert_eq!(
            rm_edl_plasma_is_blacked_out_with(&raw const s, 1e17, -1.0, &raw mut a, &raw mut d),
            RM_EDL_OUT_OF_RANGE
        );
        assert_eq!(
            rm_edl_plasma_is_blacked_out(1e17, 1e9, core::ptr::null_mut(), &raw mut d),
            RM_EDL_NULL_POINTER
        );
    }
    assert_eq!(a, 7);
}

#[test]
fn plasma_invalid_inputs_and_changed_settings() {
    let s = block();
    bad(|o, d| unsafe { rm_edl_plasma_ionization_fraction(-1.0, 1e4, 14.5, 2.25, o, d) });
    bad(|o, d| unsafe {
        rm_edl_plasma_ionization_fraction_with(&raw const s, 8000.0, 0.0, 14.5, 2.25, o, d)
    });
    bad(|o, d| unsafe { rm_edl_plasma_electron_density(8000.0, 1e4, -1.0, 2.25, o, d) });
    bad(|o, d| unsafe {
        rm_edl_plasma_electron_density_with(&raw const s, 8000.0, 1e4, 14.5, f64::NAN, o, d)
    });
    bad(|o, d| unsafe { rm_edl_plasma_plasma_frequency(-1.0, o, d) });
    bad(|o, d| unsafe { rm_edl_plasma_plasma_frequency_with(&raw const s, f64::NAN, o, d) });
    bad(|o, d| unsafe { rm_edl_plasma_critical_electron_density(0.0, o, d) });
    bad(|o, d| unsafe { rm_edl_plasma_critical_electron_density_with(&raw const s, -1.0, o, d) });
    bad(|o, d| unsafe { rm_edl_plasma_debye_length(0.0, 1e18, o, d) });
    bad(|o, d| unsafe { rm_edl_plasma_debye_length_with(&raw const s, 6000.0, 0.0, o, d) });
    bad(|o, d| unsafe { rm_edl_plasma_plasma_attenuation_db_per_m(1e17, 0.0, 1e9, o, d) });
    bad(|o, d| unsafe {
        rm_edl_plasma_plasma_attenuation_db_per_m_with(&raw const s, 1e17, 1e9, -1.0, o, d)
    });
    bad(|o, d| unsafe { rm_edl_plasma_layer_attenuation_db(1e17, 2e9, 1e9, -0.1, o, d) });
    bad(|o, d| unsafe {
        rm_edl_plasma_layer_attenuation_db_with(&raw const s, 1e17, 2e9, 1e9, f64::NAN, o, d)
    });
    let (mut a, mut b) = (1.5, 2.5);
    let mut d = detail();
    // SAFETY: all pointers are valid for the call.
    unsafe {
        assert_ne!(
            rm_edl_plasma_plasma_refractive_index(
                -1.0, 2e9, 1e9, &raw mut a, &raw mut b, &raw mut d
            ),
            RM_EDL_OK
        );
        assert_ne!(
            rm_edl_plasma_plasma_refractive_index_with(
                &raw const s,
                1e17,
                0.0,
                1e9,
                &raw mut a,
                &raw mut b,
                &raw mut d
            ),
            RM_EDL_OK
        );
    }
    assert_eq!((a, b), (1.5, 2.5));
    // Unknown settings pointer: null.
    assert_eq!(
        one(|o, d| unsafe { rm_edl_plasma_plasma_frequency_with(core::ptr::null(), 1e17, o, d) }).0,
        RM_EDL_NULL_POINTER
    );

    // A changed setting changes the result of a `_with` call in the same way as in Rust.
    let mut t = block();
    set(&mut t, "constants.elementary_charge", 1.7e-19);
    let rust = plasma::plasma_frequency_with(&t, 1e17).unwrap();
    let base = ok(|o, d| unsafe { rm_edl_plasma_plasma_frequency_with(&raw const s, 1e17, o, d) });
    let changed =
        ok(|o, d| unsafe { rm_edl_plasma_plasma_frequency_with(&raw const t, 1e17, o, d) });
    assert_ne!(base, changed);
    assert_eq!(changed.to_bits(), rust.to_bits());
}

#[test]
fn parachute_reference_rows_match_rust_bits() {
    let s = block();
    let mut seen = 0;
    for (name, xs) in rows("parachute.tsv") {
        if name.starts_with("check_") {
            continue;
        }
        seen += 1;
        if name == "drift_cov" {
            let g: Vec<Vec<f64>> = xs
                .split('|')
                .map(|a| a.split(';').map(|v| v.parse().unwrap()).collect())
                .collect();
            let want = parachute::wind_drift(&g[0], &g[1], &g[2], &g[3]).unwrap();
            let mut out = RmEdlWindDrift {
                east_m: 0.0,
                north_m: 0.0,
                time_s: 0.0,
            };
            let mut d = detail();
            // SAFETY: all pointers are valid for the call.
            let st = unsafe {
                rm_edl_parachute_wind_drift(
                    g[0].as_ptr(),
                    g[1].as_ptr(),
                    g[2].as_ptr(),
                    g[3].as_ptr(),
                    g[0].len(),
                    &raw mut out,
                    &raw mut d,
                )
            };
            assert_eq!(st, RM_EDL_OK);
            assert_eq!(out.east_m.to_bits(), want.east.to_bits());
            assert_eq!(out.north_m.to_bits(), want.north.to_bits());
            assert_eq!(out.time_s.to_bits(), want.time.to_bits());
            continue;
        }
        let x = nums(&xs);
        let (got, want) = match name.as_str() {
            "descent_rate" => (
                ok(|o, d| unsafe { rm_edl_parachute_descent_rate(x[0], x[1], x[2], x[3], o, d) }),
                parachute::descent_rate(x[0], x[1], x[2], x[3]).unwrap(),
            ),
            "drag_area_for_rate" => (
                ok(|o, d| unsafe {
                    rm_edl_parachute_drag_area_for_rate(x[0], x[1], x[2], x[3], o, d)
                }),
                parachute::drag_area_for_rate(x[0], x[1], x[2], x[3]).unwrap(),
            ),
            "canopy_diameter" => (
                ok(|o, d| unsafe { rm_edl_parachute_canopy_diameter(x[0], x[1], o, d) }),
                parachute::canopy_diameter(x[0], x[1]).unwrap(),
            ),
            "filling_time" => (
                ok(|o, d| unsafe { rm_edl_parachute_filling_time(x[0], x[1], x[2], o, d) }),
                parachute::filling_time(x[0], x[1], x[2]).unwrap(),
            ),
            "opening_load" => (
                ok(|o, d| unsafe { rm_edl_parachute_opening_load(x[0], x[1], x[2], x[3], o, d) }),
                parachute::opening_load(x[0], x[1], x[2], x[3]).unwrap(),
            ),
            "opening_load_g" => {
                let want = parachute::opening_load_g(x[0], x[1], x[2], x[3], x[4]).unwrap();
                let plain = ok(|o, d| unsafe {
                    rm_edl_parachute_opening_load_g(x[0], x[1], x[2], x[3], x[4], o, d)
                });
                let with = ok(|o, d| unsafe {
                    rm_edl_parachute_opening_load_g_with(
                        &raw const s,
                        x[0],
                        x[1],
                        x[2],
                        x[3],
                        x[4],
                        o,
                        d,
                    )
                });
                assert_eq!(with.to_bits(), want.to_bits());
                (plain, want)
            }
            other => panic!("unknown row {other}"),
        };
        assert_eq!(got.to_bits(), want.to_bits(), "{name}");
    }
    assert!(seen >= 10);
}

#[test]
fn parachute_limits_ellipse_invalid_and_changed_settings() {
    let s = block();
    bad(|o, d| unsafe { rm_edl_parachute_descent_rate(0.0, 9.8, 1.2, 4.0, o, d) });
    bad(|o, d| unsafe { rm_edl_parachute_drag_area_for_rate(1.0, 9.8, -1.0, 4.0, o, d) });
    bad(|o, d| unsafe { rm_edl_parachute_canopy_diameter(4.0, 0.0, o, d) });
    bad(|o, d| unsafe { rm_edl_parachute_filling_time(1.0, -1.0, 50.0, o, d) });
    bad(|o, d| unsafe { rm_edl_parachute_opening_load(f64::NAN, 4.0, 1.5, 0.5, o, d) });
    bad(|o, d| unsafe { rm_edl_parachute_opening_load_g(2e3, 4.0, 1.5, 0.5, 0.0, o, d) });
    bad(|o, d| unsafe {
        rm_edl_parachute_opening_load_g_with(&raw const s, 2e3, 4.0, 1.5, 0.5, -1.0, o, d)
    });

    // Changed setting: standard gravity.
    let mut t = block();
    set(&mut t, "standard_gravity", 9.0);
    let rust = parachute::opening_load_g_with(&t, 2e3, 40.0, 1.5, 0.5, 100.0).unwrap();
    let base = ok(|o, d| unsafe {
        rm_edl_parachute_opening_load_g_with(&raw const s, 2e3, 40.0, 1.5, 0.5, 100.0, o, d)
    });
    let changed = ok(|o, d| unsafe {
        rm_edl_parachute_opening_load_g_with(&raw const t, 2e3, 40.0, 1.5, 0.5, 100.0, o, d)
    });
    assert_ne!(base, changed);
    assert_eq!(changed.to_bits(), rust.to_bits());

    // Deployment limits.
    let lim = RmEdlDeploymentLimits {
        mach_min: 0.5,
        mach_max: 2.2,
        dynamic_pressure_min_pa: 300.0,
        dynamic_pressure_max_pa: 800.0,
    };
    let rl = parachute::DeploymentLimits {
        mach_min: 0.5,
        mach_max: 2.2,
        dynamic_pressure_min: 300.0,
        dynamic_pressure_max: 800.0,
    };
    let mut out = RmEdlLimitCheck {
        mach_min: -1,
        mach_max: -1,
        dynamic_pressure_min: -1,
        dynamic_pressure_max: -1,
        all: -1,
    };
    let mut d = detail();
    // SAFETY: all pointers are valid for the call.
    unsafe {
        for (m, q) in [(1.0, 500.0), (3.0, 100.0)] {
            let want = parachute::within_deployment_limits(m, q, &rl).unwrap();
            assert_eq!(
                rm_edl_parachute_within_deployment_limits(
                    m,
                    q,
                    &raw const lim,
                    &raw mut out,
                    &raw mut d
                ),
                RM_EDL_OK
            );
            assert_eq!(
                (
                    out.mach_min,
                    out.mach_max,
                    out.dynamic_pressure_min,
                    out.dynamic_pressure_max,
                    out.all
                ),
                (
                    want.mach_min.into(),
                    want.mach_max.into(),
                    want.dynamic_pressure_min.into(),
                    want.dynamic_pressure_max.into(),
                    want.all().into()
                )
            );
        }
        out.all = 9;
        assert_ne!(
            rm_edl_parachute_within_deployment_limits(
                -1.0,
                500.0,
                &raw const lim,
                &raw mut out,
                &raw mut d
            ),
            RM_EDL_OK
        );
        assert_eq!(out.all, 9);
        assert_eq!(
            rm_edl_parachute_within_deployment_limits(
                1.0,
                500.0,
                core::ptr::null(),
                &raw mut out,
                &raw mut d
            ),
            RM_EDL_NULL_POINTER
        );
    }

    // Wind drift: a count of 0 and a negative height are invalid.
    let h = [100.0, 200.0];
    let v = [5.0, 6.0];
    let e = [1.0, 2.0];
    let n = [0.0, -1.0];
    let mut w = RmEdlWindDrift {
        east_m: 1.0,
        north_m: 2.0,
        time_s: 3.0,
    };
    // SAFETY: all pointers are valid for the call.
    unsafe {
        assert_ne!(
            rm_edl_parachute_wind_drift(
                h.as_ptr(),
                v.as_ptr(),
                e.as_ptr(),
                n.as_ptr(),
                0,
                &raw mut w,
                &raw mut d
            ),
            RM_EDL_OK
        );
        let hb = [-1.0, 200.0];
        assert_ne!(
            rm_edl_parachute_wind_drift(
                hb.as_ptr(),
                v.as_ptr(),
                e.as_ptr(),
                n.as_ptr(),
                2,
                &raw mut w,
                &raw mut d
            ),
            RM_EDL_OK
        );
        assert_eq!(
            rm_edl_parachute_wind_drift(
                core::ptr::null(),
                v.as_ptr(),
                e.as_ptr(),
                n.as_ptr(),
                2,
                &raw mut w,
                &raw mut d
            ),
            RM_EDL_NULL_POINTER
        );
    }
    assert_eq!((w.east_m, w.north_m, w.time_s), (1.0, 2.0, 3.0));

    // Landing ellipse against the Rust call and the invalid inputs.
    let cov = [4.0, 0.0, 0.0, 1.0];
    let mut le = RmEdlLandingEllipse {
        major_m: 0.0,
        minor_m: 0.0,
        angle_rad: 0.0,
        share_inside: 0.0,
    };
    let want = parachute::landing_ellipse(&[[4.0, 0.0], [0.0, 1.0]], 1.0).unwrap();
    // SAFETY: all pointers are valid for the call.
    unsafe {
        assert_eq!(
            rm_edl_parachute_landing_ellipse(cov.as_ptr(), 1.0, &raw mut le, &raw mut d),
            RM_EDL_OK
        );
        assert_eq!(le.major_m.to_bits(), want.major.to_bits());
        assert_eq!(le.minor_m.to_bits(), want.minor.to_bits());
        assert_eq!(le.angle_rad.to_bits(), want.angle.to_bits());
        assert_eq!(le.share_inside.to_bits(), want.share_inside.to_bits());
        le.major_m = 5.0;
        assert_ne!(
            rm_edl_parachute_landing_ellipse(cov.as_ptr(), 0.0, &raw mut le, &raw mut d),
            RM_EDL_OK
        );
        let neg = [-1.0, 0.0, 0.0, 1.0];
        assert_ne!(
            rm_edl_parachute_landing_ellipse(neg.as_ptr(), 1.0, &raw mut le, &raw mut d),
            RM_EDL_OK
        );
    }
    assert_eq!(le.major_m, 5.0);
}
