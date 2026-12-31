//! Tests of the module `heating`: fixtures of `tools/oracle/heating.py` and the checks of the task text.

use ricemath_edl::heating::*;
use ricemath_edl::{Error, Measured, Settings, UncertainError, WarningKind};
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

fn rows() -> Vec<(String, Vec<f64>, f64, Vec<f64>)> {
    let text = fs::read_to_string(format!(
        "{}/tests/data/heating.tsv",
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

fn check_row<const N: usize>(
    plain: f64,
    p: &ricemath_edl::Propagated<f64, N>,
    value: f64,
    grad: &[f64],
) {
    assert_eq!(p.output.value.to_bits(), plain.to_bits());
    assert!(rel(plain, value) < 1e-9, "{plain} {value}");
    assert_eq!(grad.len(), N);
    for i in 0..N {
        assert!(
            rel(p.gradient[i], grad[i]) < 1e-9 || (p.gradient[i] - grad[i]).abs() < 1e-30,
            "d{i}: {} {}",
            p.gradient[i],
            grad[i]
        );
    }
}

#[test]
#[expect(clippy::too_many_lines, reason = "one test reads all the fixture rows")]
fn fixtures_value_and_gradient() {
    let mut seen = 0;
    let sds3 = [1.0; 3];
    for (name, x, value, grad) in rows() {
        if name.starts_with("check_") {
            continue;
        }
        seen += 1;
        match name.as_str() {
            "convective_mars" | "convective_air" => {
                let set = if name.ends_with("mars") {
                    SUTTON_GRAVES_MARS
                } else {
                    TR_R376_AIR
                };
                let q = convective_heat_flux(x[0], x[1], x[2], &set).unwrap();
                let p =
                    convective_heat_flux_propagate(&set, &[x[0], x[1], x[2]], &sds3, None).unwrap();
                check_row(q, &p, value, &grad);
            }
            "convective_enthalpy_air" => {
                let q =
                    convective_heat_flux_enthalpy(x[0], x[1], x[2], x[3], &TR_R376_AIR).unwrap();
                let p = convective_heat_flux_enthalpy_propagate(
                    &TR_R376_AIR,
                    &[x[0], x[1], x[2], x[3]],
                    &[1.0; 4],
                    None,
                )
                .unwrap();
                check_row(q, &p, value, &grad);
            }
            "newtonian_velocity_gradient" => {
                let q = newtonian_velocity_gradient(x[0], x[1], x[2], x[3]).unwrap();
                let p = newtonian_velocity_gradient_propagate(
                    &[x[0], x[1], x[2], x[3]],
                    &[1.0; 4],
                    None,
                )
                .unwrap();
                check_row(q, &p, value, &grad);
            }
            "fay_riddell" => {
                let a: [f64; 10] = x.clone().try_into().unwrap();
                let q = fay_riddell_heat_flux(
                    a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9],
                )
                .unwrap();
                let p = fay_riddell_heat_flux_propagate(&FAY_RIDDELL_1958, &a, &[1.0; 10], None)
                    .unwrap();
                check_row(q, &p, value, &grad);
            }
            "venus_high" | "venus_low" => {
                let q = radiative_heat_flux_venus(x[0], x[1], x[2]).unwrap();
                let p = radiative_heat_flux_venus_propagate(
                    &VENUS_RADIATIVE,
                    &[x[0], x[1], x[2]],
                    &[0.0; 3],
                    None,
                )
                .unwrap();
                check_row(q, &p, value, &grad);
            }
            "radiative_equilibrium_temperature" => {
                let q = radiative_equilibrium_temperature(x[0], x[1]).unwrap();
                let p = radiative_equilibrium_temperature_propagate(
                    &Settings::DEFAULT,
                    &[x[0], x[1]],
                    &[1.0; 2],
                    None,
                )
                .unwrap();
                check_row(q, &p, value, &grad);
            }
            "ablated_mass_per_area" => {
                let q = ablated_mass_per_area(x[0], x[1]).unwrap();
                let p = ablated_mass_per_area_propagate(&[x[0], x[1]], &[1.0; 2], None).unwrap();
                check_row(q, &p, value, &grad);
            }
            "recession_depth" => {
                let q = recession_depth(x[0], x[1], x[2]).unwrap();
                let p = recession_depth_propagate(&[x[0], x[1], x[2]], &sds3, None).unwrap();
                check_row(q, &p, value, &grad);
            }
            "shock_standoff_ratio" => {
                let q = shock_standoff_ratio(x[0], x[1], x[2]).unwrap();
                let p = shock_standoff_ratio_propagate(&[x[0], x[1], x[2]], &sds3, None).unwrap();
                check_row(q, &p, value, &grad);
            }
            other => panic!("unknown row {other}"),
        }
    }
    assert_eq!(seen, 22);
}

fn check_value(name: &str) -> f64 {
    rows().into_iter().find(|r| r.0 == name).unwrap().2
}

#[test]
fn temperature_check_value() {
    let t = radiative_equilibrium_temperature(1.0e6, 0.85).unwrap();
    assert!((t - 2_134.235_475).abs() < 5e-7);
    assert!(rel(t, check_value("check_temperature_1e6_0.85")) < 1e-12);
}

#[test]
fn bracket_is_one_when_lewis_is_one() {
    // With Le = 1 the result does not depend on the dissociation enthalpy.
    let f = |hd: f64| {
        fay_riddell_heat_flux(0.01, 1e-4, 1.0, 1e-4, 2.0e7, 1.0e6, hd, 0.71, 1.0, 5000.0).unwrap()
    };
    assert_eq!(f(0.0).to_bits(), f(1.0e7).to_bits());
    assert_eq!(check_value("check_bracket_le_1"), 1.0);
}

#[test]
fn convective_slopes() {
    let f =
        |rho: f64, v: f64, r: f64| convective_heat_flux(rho, v, r, &SUTTON_GRAVES_MARS).unwrap();
    let (rho, v, r) = (1e-3, 6000.0, 0.8);
    let slope = |a: f64, b: f64| libm_ln(a / b);
    assert!((slope(f(2.0 * rho, v, r), f(rho, v, r)) / 2f64.ln() - 0.5).abs() < 1e-12);
    assert!((slope(f(rho, v, 2.0 * r), f(rho, v, r)) / 2f64.ln() + 0.5).abs() < 1e-12);
    assert!((slope(f(rho, 2.0 * v, r), f(rho, v, r)) / 2f64.ln() - 3.0).abs() < 1e-12);
}

fn libm_ln(x: f64) -> f64 {
    x.ln()
}

#[test]
fn two_forms_of_air_agree() {
    assert!((check_value("check_air_forms_equal") - 1.0).abs() < 1e-12);
    let (rho, v, r) = (0.002, 9000.0, 0.8);
    let a = convective_heat_flux(rho, v, r, &TR_R376_AIR).unwrap();
    let b = convective_heat_flux_enthalpy(rho * v * v, r, v * v / 2.0, 0.0, &TR_R376_AIR).unwrap();
    assert!(rel(a, b) < 1e-12);
    // A set of the form Direct is not accepted for the enthalpy form.
    assert_eq!(
        convective_heat_flux_enthalpy(1e5, 1.0, 1e7, 0.0, &SUTTON_GRAVES_MARS),
        Err(Error::OutOfRange { argument: "set" })
    );
}

#[test]
fn mixture_rule() {
    let k = mixture_coefficient(&[(TR_R376_CO2, 0.5), (TR_R376_N2, 0.5)]).unwrap();
    assert!(rel(k.value(), check_value("check_mixture_co2_n2")) < 1e-12);
    assert!(mixture_coefficient(&[(TR_R376_CO2, 0.5)]).is_err());
    assert!(mixture_coefficient(&[]).is_err());
    assert!(mixture_coefficient(&[(SUTTON_GRAVES_MARS, 1.0)]).is_err());
    // one base gas gives its own coefficient
    let one = mixture_coefficient(&[(TR_R376_AR, 1.0)]).unwrap();
    assert!(rel(one.value(), TR_R376_AR.coefficient.value()) < 1e-14);
}

#[test]
fn venus_limits_and_seam() {
    assert!(radiative_heat_flux_venus(1e-3, 12001.0, 0.5).is_err());
    assert!(radiative_heat_flux_venus(1e-3, 11000.0, 0.19).is_err());
    assert!(radiative_heat_flux_venus(1e-3, 11000.0, 0.76).is_err());
    assert!(radiative_heat_flux_venus(1e-3, 12000.0, 0.75).is_ok());
    let ratio = check_value("check_venus_step_ratio");
    assert!(ratio > 1.0 && ratio < 1.001);
    // exactly at the seam the upper part is used
    let at = radiative_heat_flux_venus(1e-3, 10028.0, 0.3).unwrap();
    let below = radiative_heat_flux_venus(1e-3, 10027.999, 0.3).unwrap();
    assert!(at > below);
}

#[test]
fn venus_seam_warning_and_unavailable() {
    let set = VENUS_RADIATIVE;
    // step is about 0.02 %; a speed standard deviation of 50 m/s gives a standard deviation of about 9 %
    let r = radiative_heat_flux_venus_u(
        &set,
        Measured::exact(1e-3),
        Measured::new(10030.0, 50.0).unwrap(),
        Measured::exact(0.3),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert!(r.std_dev > 0.0);
    // a tiny speed standard deviation: the step is larger than 1 % of the standard deviation
    let e = radiative_heat_flux_venus_u(
        &set,
        Measured::exact(1e-3),
        Measured::new(10028.0, 1e-4).unwrap(),
        Measured::exact(0.3),
    );
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
}

#[test]
fn warnings_and_errors() {
    // near the lower limit of the nose radius of the Venus relation
    let r = radiative_heat_flux_venus_u(
        &VENUS_RADIATIVE,
        Measured::exact(1e-3),
        Measured::exact(11000.0),
        Measured::new(0.21, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "nose_radius");
    // Mach number near 1
    let w = shock_standoff_ratio_u(
        Measured::new(1.05, 0.1).unwrap(),
        Measured::exact(0.5),
        Measured::exact(0.3),
    )
    .unwrap();
    assert_eq!(w.warning.unwrap().input, "mach");
    assert!(shock_standoff_ratio(1.0, 0.5, 0.3).is_err());
    assert!(newtonian_velocity_gradient(1.0, 1e5, 1e5, 1.0).is_err());
    assert!(radiative_equilibrium_temperature(1e6, 1.5).is_err());
    assert!(radiative_equilibrium_temperature(0.0, 0.5).is_err());
    assert!(ablated_mass_per_area(-1.0, 1.0).is_err());
    assert!(convective_heat_flux(f64::NAN, 1.0, 1.0, &TR_R376_AIR).is_err());
    let e = radiative_heat_flux_venus_propagate(
        &VENUS_RADIATIVE,
        &[1e-3, 11000.0, 0.5],
        &[0.0, f64::NAN, 0.0],
        None,
    );
    assert!(matches!(e, Err(UncertainError::BadStdDev { .. })));
}

#[test]
fn set_standard_deviations_add_to_the_variance() {
    let mut set = SUTTON_GRAVES_MARS;
    set.coefficient = Measured::new(1.83e-4, 1.83e-5).unwrap();
    let r = convective_heat_flux_u(
        &set,
        Measured::exact(1e-4),
        Measured::exact(5000.0),
        Measured::exact(1.0),
    )
    .unwrap();
    assert!(rel(r.std_dev, 0.1 * r.value) < 1e-12);
    // all exact gives 0
    let r = convective_heat_flux_u(
        &SUTTON_GRAVES_MARS,
        Measured::exact(1e-4),
        Measured::exact(5000.0),
        Measured::exact(1.0),
    )
    .unwrap();
    assert_eq!(r.std_dev, 0.0);
    // a standard deviation of the Fay and Riddell exponent
    let mut fr = FAY_RIDDELL_1958;
    fr.lewis_exponent = Measured::new(0.52, 0.05).unwrap();
    let args = [
        0.01, 1e-4, 1.0, 1e-4, 2.0e7, 1.0e6, 1.0e7, 0.71, 1.4, 5000.0,
    ];
    let p = fay_riddell_heat_flux_propagate(&fr, &args, &[0.0; 10], None).unwrap();
    assert!(p.output.std_dev > 0.0);
}

#[test]
fn bad_correlation_is_refused() {
    let bad = [[1.0, 2.0], [2.0, 1.0]];
    let e = ablated_mass_per_area_propagate(&[1.0, 1.0], &[0.1, 0.1], Some(&bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
}

/// A fixed-seed generator (xorshift) and a Box-Muller normal draw.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        unit53(self.0)
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.next(), self.next());
        (-2.0 * u.ln()).sqrt() * (2.0 * core::f64::consts::PI * v).cos()
    }
}

#[test]
fn monte_carlo_matches_propagation() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 20000;
    // 1. convective flux (independent inputs)
    let (rho, v, r) = (1e-3, 6000.0, 0.8);
    let (srho, sv, sr) = (0.03 * rho, 0.01 * v, 0.02 * r);
    let u = convective_heat_flux_u(
        &SUTTON_GRAVES_MARS,
        Measured::new(rho, srho).unwrap(),
        Measured::new(v, sv).unwrap(),
        Measured::new(r, sr).unwrap(),
    )
    .unwrap();
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let q = convective_heat_flux(
            rho + srho * rng.normal(),
            v + sv * rng.normal(),
            r + sr * rng.normal(),
            &SUTTON_GRAVES_MARS,
        )
        .unwrap();
        s += q;
        s2 += q * q;
    }
    let mean = s / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(rel(sd, u.std_dev) < 0.03, "{sd} {}", u.std_dev);
    // 2. temperature, with a correlation of the two inputs
    let rc = [[1.0, 0.6], [0.6, 1.0]];
    let (q0, e0, sq0, se0) = (1.0e6, 0.8, 5.0e4, 0.04);
    let p = radiative_equilibrium_temperature_propagate(
        &Settings::DEFAULT,
        &[q0, e0],
        &[sq0, se0],
        Some(&rc),
    )
    .unwrap();
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (z1, z2) = (rng.normal(), rng.normal());
        let zq = z1;
        let ze = 0.6 * z1 + 0.8 * z2;
        let t = radiative_equilibrium_temperature(q0 + sq0 * zq, e0 + se0 * ze).unwrap();
        s += t;
        s2 += t * t;
    }
    let mean = s / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        rel(sd, p.output.std_dev) < 0.03,
        "{sd} {}",
        p.output.std_dev
    );
    // 3. recession depth
    let (a, b, c) = (3.0e7, 1.0e7, 1500.0);
    let u = recession_depth_u(
        Measured::new(a, 0.05 * a).unwrap(),
        Measured::new(b, 0.1 * b).unwrap(),
        Measured::new(c, 0.02 * c).unwrap(),
    )
    .unwrap();
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let d = recession_depth(
            a * (1.0 + 0.05 * rng.normal()),
            b * (1.0 + 0.1 * rng.normal()),
            c * (1.0 + 0.02 * rng.normal()),
        )
        .unwrap();
        s += d;
        s2 += d * d;
    }
    let mean = s / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(rel(sd, u.std_dev) < 0.05, "{sd} {}", u.std_dev);
}
