//! Tests of the module `parachute`: fixtures of `tools/oracle/parachute.py` and the checks of the task text.

use ricemath_edl::parachute::*;
use ricemath_edl::{Error, Measured, Settings, UncertainError};
use std::fs;

/// The top 53 bits of `v` as a number in (0, 1), exact in f64.
fn unit53(v: u64) -> f64 {
    let hi = u32::try_from(v >> 43).unwrap_or(0);
    let lo = u32::try_from((v >> 11) & 0xFFFF_FFFF).unwrap_or(0);
    (f64::from(hi) * 4_294_967_296.0 + f64::from(lo) + 0.5) / 9_007_199_254_740_992.0
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(f64::MIN_POSITIVE)
}

fn list(s: &str, sep: char) -> Vec<f64> {
    s.split(sep)
        .filter(|x| !x.is_empty())
        .map(|x| x.parse().unwrap())
        .collect()
}

fn rows() -> Vec<(String, String, String, String)> {
    let text = fs::read_to_string(format!(
        "{}/tests/data/parachute.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    text.lines()
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (
                c[0].to_owned(),
                c[1].to_owned(),
                c[2].to_owned(),
                c[3].to_owned(),
            )
        })
        .collect()
}

fn run(name: &str, x: &[f64]) -> (f64, Vec<f64>) {
    match name {
        "descent_rate" => {
            let p = descent_rate(x[0], x[1], x[2], x[3]).unwrap();
            let g = descent_rate_propagate(&[x[0], x[1], x[2], x[3]], &[1.0; 4], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "drag_area_for_rate" => {
            let p = drag_area_for_rate(x[0], x[1], x[2], x[3]).unwrap();
            let g =
                drag_area_for_rate_propagate(&[x[0], x[1], x[2], x[3]], &[1.0; 4], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "canopy_diameter" => {
            let p = canopy_diameter(x[0], x[1]).unwrap();
            let g = canopy_diameter_propagate(&[x[0], x[1]], &[1.0; 2], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "filling_time" => {
            let p = filling_time(x[0], x[1], x[2]).unwrap();
            let g = filling_time_propagate(&[x[0], x[1], x[2]], &[1.0; 3], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "opening_load" => {
            let p = opening_load(x[0], x[1], x[2], x[3]).unwrap();
            let g = opening_load_propagate(&[x[0], x[1], x[2], x[3]], &[1.0; 4], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "opening_load_g" => {
            let p = opening_load_g(x[0], x[1], x[2], x[3], x[4]).unwrap();
            let g = opening_load_g_propagate(
                &Settings::DEFAULT,
                &[x[0], x[1], x[2], x[3], x[4]],
                &[1.0; 5],
                None,
            )
            .unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        _ => panic!("unknown {name}"),
    }
}

#[test]
fn values_and_derivatives_equal_the_generator() {
    let mut n = 0;
    for (name, x, value, grad) in rows() {
        if name.starts_with("check_") || name == "drift_cov" {
            continue;
        }
        let (v, g) = run(&name, &list(&x, ','));
        let value: f64 = value.parse().unwrap();
        assert!(rel(v, value) < 1e-12, "{name}: {v} vs {value}");
        let grad = list(&grad, ',');
        assert_eq!(g.len(), grad.len());
        for (a, b) in g.iter().zip(&grad) {
            assert!(rel(*a, *b) < 1e-9, "{name} gradient {a} vs {b}");
        }
        n += 1;
    }
    assert_eq!(n, 12);
}

#[test]
fn task_numbers() {
    let v = descent_rate(100.0, 9.80665, 1.225, 0.8 * 50.0).unwrap();
    assert!((v - 6.326_700_787_7).abs() < 1e-9);
    let a = drag_area_for_rate(100.0, 9.80665, 1.225, v).unwrap();
    assert!(rel(a, 40.0) < 1e-14);
    let e = landing_ellipse(&[[1.0, 0.0], [0.0, 1.0]], 1.0).unwrap();
    assert!((e.share_inside - 0.393_469_340_3).abs() < 1e-10);
    let e = landing_ellipse(&[[1.0, 0.0], [0.0, 1.0]], 3.0).unwrap();
    assert!((e.share_inside - 0.988_891_003_5).abs() < 1e-10);
    for (name, _, value, _) in rows() {
        let expect: f64 = match name.as_str() {
            "check_share_k1" | "check_share_k3" | "check_rate_example" => value.parse().unwrap(),
            _ => continue,
        };
        let got = match name.as_str() {
            "check_share_k1" => {
                landing_ellipse(&[[1.0, 0.0], [0.0, 1.0]], 1.0)
                    .unwrap()
                    .share_inside
            }
            "check_share_k3" => {
                landing_ellipse(&[[1.0, 0.0], [0.0, 1.0]], 3.0)
                    .unwrap()
                    .share_inside
            }
            _ => v,
        };
        assert!(rel(got, expect) < 1e-12, "{name}");
    }
}

#[test]
fn errors_and_ranges() {
    assert_eq!(
        descent_rate(0.0, 9.8, 1.2, 40.0),
        Err(Error::OutOfRange { argument: "mass" })
    );
    assert_eq!(
        descent_rate(1.0, 9.8, 1.2, f64::NAN),
        Err(Error::OutOfRange {
            argument: "drag_area"
        })
    );
    assert!(opening_load(1.0, 1.0, 1.0, 0.0).is_err());
    assert!(opening_load(1.0, 1.0, 1.0, 1.0001).is_err());
    assert!(opening_load(1.0, 1.0, 1.0, 1.0).is_ok());
    assert!(filling_time(8.0, 10.0, 0.0).is_err());
    let mut s = Settings::DEFAULT;
    s.standard_gravity = Measured::exact(-1.0);
    assert_eq!(
        opening_load_g_with(&s, 1.0, 1.0, 1.0, 1.0, 1.0),
        Err(Error::BadSetting {
            setting: "standard_gravity"
        })
    );
    assert!(wind_drift(&[1.0], &[1.0, 2.0], &[1.0], &[1.0]).is_err());
    assert!(wind_drift(&[], &[], &[], &[]).is_err());
    assert!(landing_ellipse(&[[1.0, 0.5], [0.0, 1.0]], 1.0).is_err());
    assert!(landing_ellipse(&[[1.0, 2.0], [2.0, 1.0]], 1.0).is_err());
    assert!(landing_ellipse(&[[1.0, 0.0], [0.0, 1.0]], 0.0).is_err());
    assert!(matches!(
        opening_load_propagate(&[1.0; 4], &[-1.0, 0.0, 0.0, 0.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
}

#[test]
fn deployment_limits_name_each_limit() {
    let l = DeploymentLimits {
        mach_min: 0.5,
        mach_max: 2.2,
        dynamic_pressure_min: 300.0,
        dynamic_pressure_max: 800.0,
    };
    assert!(within_deployment_limits(1.0, 500.0, &l).unwrap().all());
    let c = within_deployment_limits(0.3, 900.0, &l).unwrap();
    assert!(!c.mach_min && c.mach_max && c.dynamic_pressure_min && !c.dynamic_pressure_max);
    assert!(within_deployment_limits(0.5, 800.0, &l).unwrap().all());
    let bad = DeploymentLimits { mach_min: 3.0, ..l };
    assert!(within_deployment_limits(1.0, 500.0, &bad).is_err());
}

#[test]
fn equal_layers_equal_one_layer() {
    let one = wind_drift(&[3000.0], &[5.0], &[4.0], &[-2.0]).unwrap();
    let three = wind_drift(&[1000.0; 3], &[5.0; 3], &[4.0; 3], &[-2.0; 3]).unwrap();
    assert!(
        rel(one.east, three.east) < 1e-14
            && rel(one.north, three.north) < 1e-14
            && rel(one.time, three.time) < 1e-14
    );
}

#[test]
fn drift_covariance_equals_the_generator() {
    let rows = rows();
    let (_, x, y, _) = rows.iter().find(|r| r.0 == "drift_cov").unwrap();
    let s: Vec<Vec<f64>> = x.split('|').map(|p| list(p, ';')).collect();
    let y = list(y, ',');
    let r = wind_drift_u(&s[0], &s[1], &s[2], &s[3], &s[4], &s[5], &s[6]).unwrap();
    let got = [
        r.drift.east,
        r.drift.north,
        r.drift.time,
        r.covariance[0][0],
        r.covariance[0][1],
        r.covariance[1][1],
        r.time_std_dev,
    ];
    for (a, b) in got.iter().zip(&y) {
        assert!(rel(*a, *b) < 1e-12, "{a} vs {b}");
    }
    assert_eq!(r.covariance[0][1], r.covariance[1][0]);
    let e = landing_ellipse(&r.covariance, 2.0).unwrap();
    assert!(e.major >= e.minor && e.minor >= 0.0);
}

/// Monte Carlo with a fixed seed, 5 layers: the standard deviation of the east drift from `wind_drift_u`.
#[test]
fn monte_carlo_of_drift_with_five_layers() {
    let h = [800.0, 1200.0, 1000.0, 600.0, 400.0];
    let v = [5.0, 5.5, 6.0, 6.5, 7.0];
    let u = [3.0, -2.0, 6.0, 8.0, -4.0];
    let w = [1.0, 2.0, -1.0, 0.5, 3.0];
    let su = [1.0, 1.5, 1.0, 2.0, 1.0];
    let sw = [0.5, 1.0, 1.0, 1.0, 1.5];
    let sv = [0.2, 0.2, 0.3, 0.3, 0.4];
    let r = wind_drift_u(&h, &v, &u, &w, &su, &sw, &sv).unwrap();
    let mut state: u64 = 12345;
    let mut uni = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        unit53(state)
    };
    let mut normal =
        || (-2.0 * libm_ln(uni())).sqrt() * (2.0 * core::f64::consts::PI * uni()).cos();
    let n = 20000;
    let (mut se, mut see, mut sn, mut snn, mut sen) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..n {
        let (mut uu, mut ww, mut vv) = ([0.0; 5], [0.0; 5], [0.0; 5]);
        for i in 0..5 {
            uu[i] = u[i] + su[i] * normal();
            ww[i] = w[i] + sw[i] * normal();
            vv[i] = v[i] + sv[i] * normal();
        }
        let d = wind_drift(&h, &vv, &uu, &ww).unwrap();
        se += d.east;
        see += d.east * d.east;
        sn += d.north;
        snn += d.north * d.north;
        sen += d.east * d.north;
    }
    let nf = f64::from(n);
    let var_e = see / nf - (se / nf).powi(2);
    let var_n = snn / nf - (sn / nf).powi(2);
    let cov = sen / nf - se / nf * sn / nf;
    assert!(
        rel(var_e.sqrt(), r.covariance[0][0].sqrt()) < 0.03,
        "{var_e} {}",
        r.covariance[0][0]
    );
    assert!(
        rel(var_n.sqrt(), r.covariance[1][1].sqrt()) < 0.03,
        "{var_n} {}",
        r.covariance[1][1]
    );
    assert!((cov - r.covariance[0][1]).abs() < 0.1 * (var_e * var_n).sqrt());
}

fn libm_ln(x: f64) -> f64 {
    x.ln()
}
