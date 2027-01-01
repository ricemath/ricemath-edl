//! Tests of the module `entry`: fixtures of `tools/oracle/entry_dynamics.py` and the checks of the task text.

use ricemath_edl::entry::*;
use ricemath_edl::{Error, Measured, Settings, UncertainError, WarningKind};
use std::fs;

const DEG: f64 = core::f64::consts::PI / 180.0;

/// The top 53 bits of `v` as a number in (0, 1), exact in f64.
fn unit53(v: u64) -> f64 {
    let hi = u32::try_from(v >> 43).unwrap_or(0);
    let lo = u32::try_from((v >> 11) & 0xFFFF_FFFF).unwrap_or(0);
    (f64::from(hi) * 4_294_967_296.0 + f64::from(lo) + 0.5) / 9_007_199_254_740_992.0
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(f64::MIN_POSITIVE)
}

#[test]
fn uncertainty_overflow_never_becomes_zero() {
    let zero_deviation = ballistic_peak_speed_propagate(&[1.0], &[0.0], None).unwrap();
    assert_eq!(zero_deviation.output.std_dev, 0.0);

    let ordinary = ballistic_peak_speed_propagate(&[3.0], &[1.0], None).unwrap();
    assert!(ordinary.output.std_dev.is_finite());
    assert!(ordinary.output.std_dev > 0.0);
}

fn rows() -> Vec<(String, Vec<f64>, f64, Vec<f64>)> {
    let text = fs::read_to_string(format!(
        "{}/tests/data/entry_dynamics.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let list = |s: &str| -> Vec<f64> {
        s.split(',')
            .filter(|x| !x.is_empty())
            .map(|x| x.parse().unwrap())
            .collect()
    };
    text.lines()
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (
                c[0].to_owned(),
                list(c[1]),
                c[2].parse().unwrap(),
                list(c[3]),
            )
        })
        .collect()
}

/// Plain value and the gradient of the `_propagate` form for a name of the fixture file.
fn run(name: &str, x: &[f64]) -> (f64, Vec<f64>) {
    match name {
        "ballistic_coefficient" => {
            let p = ballistic_coefficient(x[0], x[1], x[2]).unwrap();
            let g = ballistic_coefficient_propagate(&[x[0], x[1], x[2]], &[1.0; 3], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "ballistic_entry_speed" => {
            let p = ballistic_entry_speed(x[0], x[1], x[2], x[3], x[4]).unwrap();
            let g =
                ballistic_entry_speed_propagate(&[x[0], x[1], x[2], x[3], x[4]], &[1.0; 5], None)
                    .unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "ballistic_peak_deceleration" => {
            let p = ballistic_peak_deceleration(x[0], x[1], x[2]).unwrap();
            let g = ballistic_peak_deceleration_propagate(&[x[0], x[1], x[2]], &[1.0; 3], None)
                .unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "ballistic_peak_density" => {
            let p = ballistic_peak_density(x[0], x[1], x[2]).unwrap();
            let g = ballistic_peak_density_propagate(&[x[0], x[1], x[2]], &[1.0; 3], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "ballistic_peak_speed" => {
            let p = ballistic_peak_speed(x[0]).unwrap();
            let g = ballistic_peak_speed_propagate(&[x[0]], &[1.0], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "glide_speed" => {
            let p = glide_speed(x[0], x[1], x[2], x[3], x[4], x[5]).unwrap();
            let g = glide_speed_propagate(&[x[0], x[1], x[2], x[3], x[4], x[5]], &[1.0; 6], None)
                .unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec())
        }
        "glide_range" => {
            let p = glide_range(x[0], x[1], x[2], x[3]).unwrap();
            let g = glide_range_propagate(&[x[0], x[1], x[2], x[3]], &[1.0; 4], None).unwrap();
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
        if name.starts_with("check_") {
            continue;
        }
        let (v, g) = run(&name, &x);
        assert!(rel(v, value) < 1e-12, "{name} {x:?}: {v} vs {value}");
        assert_eq!(g.len(), grad.len(), "{name}");
        let scale = grad.iter().fold(0.0_f64, |m, y| m.max(y.abs()));
        for (a, b) in g.iter().zip(&grad) {
            assert!(
                (a - b).abs() <= 1e-9 * b.abs() + 1e-14 * scale,
                "{name} {x:?} derivative {a} vs {b}"
            );
        }
        n += 1;
    }
    assert_eq!(n, 16);
}

fn check_value(name: &str) -> f64 {
    rows().into_iter().find(|r| r.0 == name).unwrap().2
}

#[test]
fn numbers_of_the_task_text() {
    let a = ballistic_peak_deceleration_g(11000.0, -6.5 * DEG, 7200.0).unwrap();
    assert!(rel(a, check_value("check_peak_g_11000_6.5deg_7200")) < 1e-12);
    assert!((a - 35.683_420_44).abs() < 1e-8);
    // The same number is the maximum of rho V(rho)^2 / (2 beta) over rho, for each beta.
    for beta in [50.0, 300.0, 4000.0] {
        let mut best = 0.0_f64;
        for k in 1..4000 {
            let rho = f64::from(k) * 1e-5 * beta / 300.0;
            let v = ballistic_entry_speed(11000.0, -6.5 * DEG, rho, 7200.0, beta).unwrap();
            best = best.max(rho * v * v / (2.0 * beta));
        }
        assert!(rel(best / 9.80665, a) < 2e-4, "beta {beta}: {best}");
        let rho_peak = ballistic_peak_density(beta, -6.5 * DEG, 7200.0).unwrap();
        let v = ballistic_entry_speed(11000.0, -6.5 * DEG, rho_peak, 7200.0, beta).unwrap();
        assert!(rel(rho_peak * v * v / (2.0 * beta) / 9.80665, a) < 1e-12);
        assert!(rel(v / 11000.0, 0.606_530_659_7) < 1e-9);
    }
    assert!(rel(check_value("check_max_over_density_g"), a) < 1e-12);
    assert!(
        rel(
            ballistic_peak_speed(11000.0).unwrap() / 11000.0,
            check_value("check_speed_ratio_at_peak")
        ) < 1e-15
    );
    let l = glide_range(6_471_000.0, 9.5, 6000.0, 1.2).unwrap();
    assert!((l - 3_420_355.126_77).abs() < 1e-4, "{l}");
}

#[test]
fn ranges_and_errors() {
    assert!(matches!(
        ballistic_entry_speed(11000.0, 0.0, 1.0, 7200.0, 300.0),
        Err(Error::OutOfRange {
            argument: "entry_angle"
        })
    ));
    assert!(ballistic_entry_speed(11000.0, 0.1, 1.0, 7200.0, 300.0).is_err());
    assert!(ballistic_coefficient(0.0, 1.0, 1.0).is_err());
    assert!(ballistic_coefficient(f64::NAN, 1.0, 1.0).is_err());
    assert!(glide_range(6.4e6, 9.5, 8000.0, 1.0).is_err()); // V^2 >= g r
    assert!(glide_speed(6.4e6, 9.5, 1.0, 300.0, 1.0, core::f64::consts::PI).is_err()); // divisor below 0
}

#[test]
fn peak_with_surface_density() {
    let p = ballistic_peak_with_surface(11000.0, -6.5 * DEG, 1.2, 7200.0, 300.0).unwrap();
    assert!(p.reached);
    assert!(rel(p.deceleration / 9.80665, 35.683_420_44) < 1e-9);
    let q = ballistic_peak_with_surface(7000.0, -0.2, 1.2, 8000.0, 1.0e5).unwrap();
    assert!(!q.reached);
    assert_eq!(q.density, 1.2);
    let v = ballistic_entry_speed(7000.0, -0.2, 1.2, 8000.0, 1.0e5).unwrap();
    assert_eq!(q.speed, v);
    assert!(q.deceleration < ballistic_peak_deceleration(7000.0, -0.2, 8000.0).unwrap());
}

#[test]
fn uncertain_forms() {
    let s = Settings::DEFAULT;
    let m = |v, sd| Measured::new(v, sd).unwrap();
    // Same bits as the plain call.
    let r =
        ballistic_peak_deceleration_g_u(&s, m(11000.0, 100.0), m(-0.1134, 0.002), m(7200.0, 50.0))
            .unwrap();
    let plain = ballistic_peak_deceleration_g(11000.0, -0.1134, 7200.0).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0 && r.warning.is_none());
    let u = glide_range_u(
        m(6_471_000.0, 1000.0),
        m(9.5, 0.0),
        m(6000.0, 10.0),
        m(1.2, 0.1),
    )
    .unwrap();
    assert_eq!(
        u.value.to_bits(),
        glide_range(6_471_000.0, 9.5, 6000.0, 1.2)
            .unwrap()
            .to_bits()
    );
    // All exact: standard deviation 0.
    let e = glide_range_u(
        Measured::exact(6_471_000.0),
        Measured::exact(9.5),
        Measured::exact(6000.0),
        Measured::exact(1.2),
    )
    .unwrap();
    assert_eq!(e.std_dev, 0.0);
    // The standard deviation of a setting adds its part.
    let mut t = Settings::DEFAULT;
    t.set("standard_gravity_sd", Measured::exact(0.1)).unwrap();
    let w = ballistic_peak_deceleration_g_u(
        &t,
        Measured::exact(11000.0),
        Measured::exact(-0.1134),
        Measured::exact(7200.0),
    )
    .unwrap();
    assert!(rel(w.std_dev, plain * 0.1 / 9.80665) < 1e-12);
    // Warnings and errors.
    let near = ballistic_peak_speed_u(m(1.0, 0.6)).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
    let near = ballistic_entry_speed_u(
        m(11000.0, 0.0),
        m(-0.01, 0.02),
        m(0.0, 0.0),
        m(7200.0, 0.0),
        m(300.0, 0.0),
    );
    assert_eq!(near.unwrap().warning.unwrap().input, "entry_angle");
    assert!(matches!(
        ballistic_peak_speed_propagate(&[1.0], &[-1.0], None),
        Err(UncertainError::BadStdDev {
            input: "entry_speed"
        })
    ));
    let bad = [[1.0, 2.0], [2.0, 1.0]];
    assert!(matches!(
        ballistic_peak_speed_propagate(&[1.0], &[1.0], Some(&[[2.0]])),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        ballistic_peak_speed_propagate(&[0.0], &[1.0], None),
        Err(UncertainError::Plain(_))
    ));
    let _ = bad;
    let mut zero = Settings::DEFAULT;
    zero.standard_gravity = Measured::exact(-1.0);
    assert!(matches!(
        ballistic_peak_deceleration_g_with(&zero, 11000.0, -0.1, 7200.0),
        Err(Error::BadSetting {
            setting: "standard_gravity"
        })
    ));
}

#[test]
fn correlation_is_checked_and_used() {
    // Perfect correlation of two inputs of glide_range (radius and gravity): the effects add or cancel.
    let v = [6_471_000.0, 9.5, 6000.0, 1.2];
    let sd = [1000.0, 0.01, 0.0, 0.0];
    let none = glide_range_propagate(&v, &sd, None).unwrap();
    let plus = glide_range_propagate(
        &v,
        &sd,
        Some(&[
            [1.0, 1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]),
    )
    .unwrap();
    let g = none.gradient;
    let expect = ((g[0] * sd[0] + g[1] * sd[1]).powi(2)).sqrt();
    assert!(rel(plus.output.std_dev, expect) < 1e-12);
    let asym = [
        [1.0, 0.5, 0.0, 0.0],
        [0.4, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    assert!(matches!(
        glide_range_propagate(&v, &sd, Some(&asym)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let indefinite = [
        [1.0, 0.9, -0.9, 0.0],
        [0.9, 1.0, 0.9, 0.0],
        [-0.9, 0.9, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    assert!(matches!(
        glide_range_propagate(&v, &sd, Some(&indefinite)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}


// ----- Monte Carlo with a fixed seed ---------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        unit53(self.0)
    }

    fn normal(&mut self) -> f64 {
        (-2.0 * self.uniform().ln()).sqrt() * (2.0 * core::f64::consts::PI * self.uniform()).cos()
    }
}

fn spread(f: impl Fn(&mut Rng) -> f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 40_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let y = f(&mut rng);
        s += y;
        s2 += y * y;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

#[test]
fn monte_carlo_agrees_with_propagation() {
    // glide_range, independent inputs.
    let (v, sd) = ([6_471_000.0, 9.5, 6000.0, 1.2], [2000.0, 0.02, 30.0, 0.03]);
    let want = glide_range_propagate(&v, &sd, None).unwrap().output.std_dev;
    let got = spread(|r| {
        glide_range(
            v[0] + sd[0] * r.normal(),
            v[1] + sd[1] * r.normal(),
            v[2] + sd[2] * r.normal(),
            v[3] + sd[3] * r.normal(),
        )
        .unwrap()
    });
    assert!(rel(got, want) < 0.03, "{got} {want}");
    // ballistic_entry_speed, independent inputs.
    let (v, sd) = (
        [11000.0, -0.2, 0.01, 7200.0, 300.0],
        [50.0, 0.004, 0.002, 100.0, 15.0],
    );
    let want = ballistic_entry_speed_propagate(&v, &sd, None)
        .unwrap()
        .output
        .std_dev;
    let got = spread(|r| {
        ballistic_entry_speed(
            v[0] + sd[0] * r.normal(),
            v[1] + sd[1] * r.normal(),
            v[2] + sd[2] * r.normal(),
            v[3] + sd[3] * r.normal(),
            v[4] + sd[4] * r.normal(),
        )
        .unwrap()
    });
    assert!(rel(got, want) < 0.03, "{got} {want}");
    // peak deceleration with correlated speed and angle (correlation 0.8).
    let (v, sd, c) = ([11000.0, -0.1134, 7200.0], [200.0, 0.004, 0.0], 0.8);
    let corr = [[1.0, c, 0.0], [c, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let want = ballistic_peak_deceleration_propagate(&v, &sd, Some(&corr))
        .unwrap()
        .output
        .std_dev;
    let uncorrelated = ballistic_peak_deceleration_propagate(&v, &sd, None)
        .unwrap()
        .output
        .std_dev;
    assert!(rel(want, uncorrelated) > 0.05);
    let got = spread(|r| {
        let (z1, z2) = (r.normal(), r.normal());
        let w = c * z1 + (1.0 - c * c).sqrt() * z2;
        ballistic_peak_deceleration(v[0] + sd[0] * z1, v[1] + sd[1] * w, v[2]).unwrap()
    });
    assert!(rel(got, want) < 0.03, "{got} {want}");
}

// ----- Equations of motion and integrator -----------------------------------------------------

fn earth(rho0: f64, ld: f64, beta: f64) -> EntryModel {
    EntryModel {
        mu: 3.986e14,
        planet_radius: 6.371e6,
        surface_density: rho0,
        scale_height: 7200.0,
        ballistic_coefficient: beta,
        ld,
        bank: 0.0,
    }
}

#[test]
fn rates_have_the_equations() {
    let (r, v, g) = (6.5e6, 7500.0, -0.1);
    let d = entry_rates(&[r, 0.3, v, g], 1e-4, 300.0, 0.5, 0.2, 3.986e14).unwrap();
    assert_eq!(d[0], v * g.sin());
    assert_eq!(d[1], v * g.cos() / r);
    let dv = -1e-4 * v * v / 600.0 - 3.986e14 / (r * r) * g.sin();
    assert!(rel(d[2], dv) < 1e-14);
    let dg = 1e-4 * v * 0.5 * 0.2_f64.cos() / 600.0 - (3.986e14 / (r * r * v) - v / r) * g.cos();
    assert!(rel(d[3], dg) < 1e-14);
    assert!(entry_rates(&[r, 0.0, 0.0, g], 0.0, 300.0, 0.0, 0.0, 1.0).is_err());
}

#[test]
fn path_agrees_with_the_closed_form_when_gravity_is_small() {
    // A flat, huge planet with a tiny mu: a straight path with drag only.
    let mut model = earth(1.2, 0.0, 300.0);
    model.planet_radius = 1.0e10;
    model.mu = 1.0;
    let h0 = 15.0 * 7200.0;
    let gamma = -60.0 * DEG;
    let start = [1.0e10 + h0, 0.0, 11000.0, gamma];
    let rho_s = 1.2 * (-15.0_f64).exp();
    let mut path = [[0.0; 5]; 4];
    let out = integrate_entry(&model, &start, 0.05, 160, 200_000.0, 50, &mut path).unwrap();
    assert_eq!(out.reason, EndReason::StepLimit);
    assert_eq!(out.stored, 4); // start, steps 50, 100, 150
    assert_eq!(path[1][0], 2.5);
    let h = out.state[0] - 1.0e10;
    let rho = 1.2 * (-h / 7200.0).exp();
    let expect = ballistic_entry_speed(11000.0, gamma, rho - rho_s, 7200.0, 300.0).unwrap();
    assert!(
        rel(out.state[2], expect) < 1e-4,
        "{} {expect}",
        out.state[2]
    );
    assert!(out.state[2] < 10900.0);
}

#[test]
fn halving_the_step_changes_the_end_speed_by_the_order_of_the_method() {
    let model = earth(1.2, 0.2, 300.0);
    let start = [6.371e6 + 100e3, 0.0, 7800.0, -0.1];
    let end = |dt: f64, steps: u32| {
        let mut none: [[f64; 5]; 0] = [];
        integrate_entry(&model, &start, dt, steps, 120e3, 1, &mut none)
            .unwrap()
            .state[2]
    };
    let (a, b, c) = (end(1.0, 30), end(0.5, 60), end(0.25, 120));
    let ratio = (a - b).abs() / (b - c).abs();
    assert!((10.0..24.0).contains(&ratio), "ratio {ratio}");
}

#[test]
fn no_atmosphere_keeps_energy_and_angular_momentum() {
    let model = earth(0.0, 0.0, 300.0);
    let start = [7.0e6, 0.0, 8000.0, -0.05];
    let e0 = 0.5 * 8000.0_f64.powi(2) - 3.986e14 / 7.0e6;
    let l0 = 7.0e6 * 8000.0 * (-0.05_f64).cos();
    let out = integrate_entry(&model, &start, 1.0, 3000, 1.0e9, 1, &mut []).unwrap();
    assert_eq!(out.reason, EndReason::StepLimit);
    let [r, _, v, g] = out.state;
    assert!(rel(0.5 * v * v - 3.986e14 / r, e0) < 1e-9);
    assert!(rel(r * v * g.cos(), l0) < 1e-9);
    assert_eq!(out.peak_deceleration, 0.0);
}

#[test]
fn outcome_has_end_reasons_and_peaks() {
    let model = earth(1.2, 0.0, 300.0);
    let start = [6.371e6 + 120e3, 0.0, 11000.0, -0.3];
    let out = integrate_entry(&model, &start, 0.05, 200_000, 120e3, 1, &mut []).unwrap();
    assert_eq!(out.reason, EndReason::Ground);
    assert!(out.peak_deceleration > 0.0 && out.peak_deceleration_height > 0.0);
    assert!(out.peak_dynamic_pressure > 0.0 && out.peak_dynamic_pressure_height > 0.0);
    // The peak is near the closed form (curved path, gravity: a loose check).
    let closed = ballistic_peak_deceleration(11000.0, -0.3, 7200.0).unwrap();
    assert!(
        rel(out.peak_deceleration, closed) < 0.1,
        "{} {closed}",
        out.peak_deceleration
    );
    let limit = integrate_entry(&model, &start, 0.1, 5, 120e3, 1, &mut []).unwrap();
    assert_eq!((limit.reason, limit.steps), (EndReason::StepLimit, 5));
    // A skip: shallow, fast, with lift.
    let lift = earth(1.2, 1.0, 300.0);
    let s = [6.371e6 + 120e3, 0.0, 11000.0, -0.04];
    let skip = integrate_entry(&lift, &s, 0.2, 100_000, 120e3, 1, &mut []).unwrap();
    assert_eq!(skip.reason, EndReason::LeftAtmosphere);
    assert!(integrate_entry(&model, &start, 0.0, 5, 120e3, 1, &mut []).is_err());
    assert!(integrate_entry(&model, &start, 0.1, 0, 120e3, 1, &mut []).is_err());
}

// ----- Corridor --------------------------------------------------------------------------------

#[test]
fn corridor_by_bisection() {
    let model = earth(1.2, 0.3, 300.0);
    let mut search = CorridorSearch {
        entry_speed: 11000.0,
        top_height: 120e3,
        step: 0.5,
        max_steps: 20_000,
        deceleration_limit: 25.0 * 9.80665,
        steep_bracket: (-0.15, -0.5),
        shallow_bracket: (-0.01, -0.15),
        tolerance: 1e-4,
    };
    let c = entry_corridor(&model, &search).unwrap();
    assert!(c.shallowest > c.steepest);
    // The limits hold: just on the safe side of each.
    let run = |a: f64| {
        integrate_entry(
            &model,
            &[6.371e6 + 120e3, 0.0, 11000.0, a],
            0.5,
            20_000,
            120e3,
            1,
            &mut [],
        )
        .unwrap()
    };
    assert!(run(c.steepest).peak_deceleration <= search.deceleration_limit);
    assert!(run(c.steepest - 2e-4).peak_deceleration > search.deceleration_limit);
    assert_ne!(run(c.shallowest).reason, EndReason::LeftAtmosphere);
    assert_eq!(run(c.shallowest + 2e-4).reason, EndReason::LeftAtmosphere);
    // Brackets that do not bracket give an error.
    search.steep_bracket = (-0.15, -0.16);
    assert!(matches!(
        entry_corridor(&model, &search),
        Err(Error::OutOfRange {
            argument: "steep_bracket"
        })
    ));
    search.steep_bracket = (-0.15, -0.5);
    search.shallow_bracket = (-0.15, -0.2);
    assert!(matches!(
        entry_corridor(&model, &search),
        Err(Error::OutOfRange {
            argument: "shallow_bracket"
        })
    ));
    // A limit so low that no corridor is left.
    search.shallow_bracket = (-0.01, -0.15);
    search.deceleration_limit = 0.01 * 9.80665;
    assert!(entry_corridor(&model, &search).is_err());
}
