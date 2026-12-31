//! Tests of the module `plasma`: fixtures of `tools/oracle/plasma.py` and the checks of the task text.

use ricemath_edl::plasma::*;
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

type Row = (String, Vec<f64>, f64, Vec<f64>);

fn rows() -> Vec<Row> {
    let text = fs::read_to_string(format!(
        "{}/tests/data/plasma.tsv",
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

fn check_value(name: &str) -> f64 {
    rows().into_iter().find(|r| r.0 == name).unwrap().2
}

/// The plain value (with the settings), and the gradient and the standard deviation of the `_propagate`
/// form (inputs exact, so the standard deviation comes from the settings only).
fn run(s: &Settings, name: &str, x: &[f64]) -> (f64, Vec<f64>, f64) {
    let z4 = [0.0; 4];
    let z3 = [0.0; 3];
    match name {
        "ionization_fraction" => {
            let a = [x[0], x[1], x[2], x[3]];
            let p = ionization_fraction_with(s, a[0], a[1], a[2], a[3]).unwrap();
            let g = ionization_fraction_propagate(s, &a, &z4, None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec(), g.output.std_dev)
        }
        "electron_density" => {
            let a = [x[0], x[1], x[2], x[3]];
            let p = electron_density_with(s, a[0], a[1], a[2], a[3]).unwrap();
            let g = electron_density_propagate(s, &a, &z4, None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec(), g.output.std_dev)
        }
        "plasma_frequency" => {
            let p = plasma_frequency_with(s, x[0]).unwrap();
            let g = plasma_frequency_propagate(s, &[x[0]], &[0.0], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec(), g.output.std_dev)
        }
        "critical_electron_density" => {
            let p = critical_electron_density_with(s, x[0]).unwrap();
            let g = critical_electron_density_propagate(s, &[x[0]], &[0.0], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec(), g.output.std_dev)
        }
        "debye_length" => {
            let p = debye_length_with(s, x[0], x[1]).unwrap();
            let g = debye_length_propagate(s, &[x[0], x[1]], &[0.0; 2], None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec(), g.output.std_dev)
        }
        "plasma_refractive_index_re" | "plasma_refractive_index_im" => {
            let a = [x[0], x[1], x[2]];
            let (re, im) = plasma_refractive_index_with(s, a[0], a[1], a[2]).unwrap();
            let [gr, gi] = plasma_refractive_index_propagate(s, &a, &z3, None).unwrap();
            assert_eq!(gr.output.value.to_bits(), re.to_bits());
            assert_eq!(gi.output.value.to_bits(), im.to_bits());
            if name.ends_with("_re") {
                (re, gr.gradient.to_vec(), gr.output.std_dev)
            } else {
                (im, gi.gradient.to_vec(), gi.output.std_dev)
            }
        }
        "plasma_attenuation_db_per_m" => {
            let a = [x[0], x[1], x[2]];
            let p = plasma_attenuation_db_per_m_with(s, a[0], a[1], a[2]).unwrap();
            let g = plasma_attenuation_db_per_m_propagate(s, &a, &z3, None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec(), g.output.std_dev)
        }
        "layer_attenuation_db" => {
            let a = [x[0], x[1], x[2], x[3]];
            let p = layer_attenuation_db_with(s, a[0], a[1], a[2], a[3]).unwrap();
            let g = layer_attenuation_db_propagate(s, &a, &z4, None).unwrap();
            assert_eq!(g.output.value.to_bits(), p.to_bits());
            (p, g.gradient.to_vec(), g.output.std_dev)
        }
        other => panic!("unknown {other}"),
    }
}

/// The settings with a standard deviation 1 on the number `i` (`eps_0`, `m_e`, `e`, `k`, `h`, `c`) only.
fn unit_sd(i: usize) -> Settings {
    let mut s = Settings::DEFAULT;
    let m =
        |v: Measured<f64>, on: bool| Measured::new(v.value(), if on { 1.0 } else { 0.0 }).unwrap();
    s.vacuum_permittivity = m(s.vacuum_permittivity, i == 0);
    let c = &mut s.constants;
    c.electron_mass = m(c.electron_mass, i == 1);
    c.elementary_charge = m(c.elementary_charge, i == 2);
    c.boltzmann_constant = m(c.boltzmann_constant, i == 3);
    c.planck_constant = m(c.planck_constant, i == 4);
    c.speed_of_light = m(c.speed_of_light, i == 5);
    s
}

#[test]
fn values_and_gradients_equal_the_generator() {
    let mut n = 0;
    for (name, x, value, grad) in rows() {
        if name.starts_with("check_") || name.starts_with("setting_") {
            continue;
        }
        let (v, g, _) = run(&Settings::DEFAULT, &name, &x);
        assert!(rel(v, value) < 1e-12, "{name} {x:?}: {v} vs {value}");
        for (i, (a, b)) in g.iter().zip(&grad).enumerate() {
            assert!(rel(*a, *b) < 1e-9, "{name} {x:?} d{i}: {a} vs {b}");
        }
        n += 1;
    }
    assert!(n >= 25);
}

#[test]
fn setting_partials_equal_the_generator() {
    let mut n = 0;
    for (name, x, value, grad) in rows() {
        let Some(base) = name.strip_prefix("setting_") else {
            continue;
        };
        for (i, want) in grad.iter().enumerate() {
            let (v, _, sd) = run(&unit_sd(i), base, &x);
            assert!(rel(v, value) < 1e-12, "{name}");
            // The standard deviation is |partial|; a partial of 0 stays 0.
            assert!(
                (sd - want.abs()).abs() <= 1e-9 * want.abs().max(1e-300),
                "{name} setting {i}: {sd} vs {want}"
            );
        }
        n += 1;
    }
    assert!(n >= 12);
}

#[test]
fn numbers_of_the_task_text() {
    let f = plasma_frequency(1e18).unwrap();
    assert!(rel(f, 8_978_662_811.33) < 1e-11);
    assert!(rel(f, check_value("check_plasma_frequency_1e18")) < 1e-13);
    let n = critical_electron_density(1575.42e6).unwrap();
    assert!(rel(n, 3.078_714_270_45e16) < 1e-11);
    assert!(rel(n, check_value("check_critical_density_gps_l1")) < 1e-13);
    let l = debye_length(6000.0, 1e18).unwrap();
    assert!(rel(l, 5.345_412_659_86e-6) < 1e-11);
    assert!(rel(l, check_value("check_debye_6000_1e18")) < 1e-13);
    let x = ionization_fraction(8000.0, 10000.0, 14.534, 2.25).unwrap();
    assert!(rel(x, 0.007_743_172_230_369) < 1e-11);
    assert!(rel(x, check_value("check_ionization_8000")) < 1e-12);
    let ne = electron_density(8000.0, 10000.0, 14.534, 2.25).unwrap();
    assert!(rel(ne, 6.956_580_023_392e20) < 1e-11);
    assert!(rel(ne, check_value("check_density_8000")) < 1e-12);
    let (re, im) = plasma_refractive_index(1e17, 2.2875e9, 1e9).unwrap();
    assert!((re - 0.072_684_149_781).abs() < 1e-11);
    assert!((im + 0.733_826_130_715).abs() < 1e-11);
    let a = plasma_attenuation_db_per_m(1e17, 2.2875e9, 1e9).unwrap();
    assert!(rel(a, 305.581_984_931) < 1e-11);
    let layer = layer_attenuation_db(1e17, 2.2875e9, 1e9, 0.25).unwrap();
    assert!(rel(layer, a * 0.25) < 1e-14);
}

#[test]
fn low_temperature_gives_a_small_number_and_not_zero() {
    let x = ionization_fraction(300.0, 101_325.0, 14.534, 2.25).unwrap();
    assert!(x > 0.0);
    assert!(rel(x, check_value("check_ionization_300K")) < 1e-9);
    let y = ionization_fraction(100.0, 101_325.0, 14.534, 2.25).unwrap();
    assert!((0.0..1e-300).contains(&y));
    let hot = ionization_fraction(1e6, 1.0, 1.0, 1.0).unwrap();
    assert!(hot < 1.0 && hot > 0.999);
}

#[test]
fn refractive_index_edges() {
    // density 0: index 1
    assert_eq!(plasma_refractive_index(0.0, 1e9, 1e8).unwrap(), (1.0, 0.0));
    assert_eq!(plasma_refractive_index(0.0, 1e9, 0.0).unwrap(), (1.0, 0.0));
    // no collisions above the plasma frequency: no attenuation
    assert_eq!(
        plasma_attenuation_db_per_m(1e16, 2.2875e9, 0.0).unwrap(),
        0.0
    );
    // no collisions below it: the index is imaginary and the wave is damped
    let (re, im) = plasma_refractive_index(1e19, 1e9, 0.0).unwrap();
    assert_eq!(re, 0.0);
    assert!(im < 0.0);
    assert!(plasma_attenuation_db_per_m(1e19, 1e9, 0.0).unwrap() > 0.0);
    // the real part is never negative
    for n in [1e14, 1e16, 1e18, 1e20] {
        let (re, im) = plasma_refractive_index(n, 1.5e9, 2e8).unwrap();
        assert!(re >= 0.0 && im <= 0.0);
    }
    // a small imaginary part keeps its digits: Im n = Im eps / 2 to first order
    let (re, im) = plasma_refractive_index(1e5, 1e9, 1e3).unwrap();
    assert!(rel(re, 1.0) < 1e-6);
    let wp2 = 1e5 * 1.602_176_634e-19_f64.powi(2) / (8.854_187_818_8e-12 * 9.109_383_713_9e-31);
    let w = 2.0 * core::f64::consts::PI * 1e9;
    let want = -0.5 * (1e3 / w) * wp2 / (w * w + 1e6);
    assert!(im < 0.0 && rel(im, want) < 1e-6);
}

#[test]
fn blackout_flag() {
    let nc = critical_electron_density(1575.42e6).unwrap();
    assert!(is_blacked_out(nc * 1.001, 1575.42e6).unwrap());
    assert!(!is_blacked_out(nc * 0.999, 1575.42e6).unwrap());
    assert!(!is_blacked_out(0.0, 1575.42e6).unwrap());
    assert!(matches!(
        is_blacked_out(1e17, 0.0),
        Err(Error::OutOfRange { .. })
    ));
    assert!(matches!(
        is_blacked_out(-1.0, 1e9),
        Err(Error::OutOfRange { .. })
    ));
}

#[test]
fn errors_and_settings() {
    assert!(matches!(
        ionization_fraction(0.0, 1.0, 1.0, 1.0),
        Err(Error::OutOfRange {
            argument: "temperature"
        })
    ));
    assert!(ionization_fraction(1000.0, -1.0, 1.0, 1.0).is_err());
    assert!(ionization_fraction(f64::NAN, 1.0, 1.0, 1.0).is_err());
    assert!(plasma_frequency(-1.0).is_err());
    assert!(critical_electron_density(0.0).is_err());
    assert!(debye_length(100.0, 0.0).is_err());
    assert!(plasma_refractive_index(1e16, 1e9, -1.0).is_err());
    assert!(layer_attenuation_db(1e16, 1e9, 1e8, -0.1).is_err());
    let mut s = Settings::DEFAULT;
    s.vacuum_permittivity = Measured::exact(-1.0);
    assert!(matches!(
        plasma_frequency_with(&s, 1e18),
        Err(Error::BadSetting {
            setting: "vacuum_permittivity"
        })
    ));
    s.set(
        "vacuum_permittivity",
        Measured::exact(2.0 * 8.854_187_818_8e-12),
    )
    .unwrap();
    let f = plasma_frequency_with(&s, 1e18).unwrap();
    assert!(rel(f * 2.0_f64.sqrt(), plasma_frequency(1e18).unwrap()) < 1e-12);
    assert_eq!(
        Settings::DEFAULT
            .get("vacuum_permittivity")
            .unwrap()
            .value(),
        8.854_187_818_8e-12
    );
}

#[test]
fn warnings_and_unavailable() {
    let s = Settings::DEFAULT;
    let r = plasma_frequency_u(&s, Measured::new(0.0, 1e10).unwrap());
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = plasma_frequency_u(&s, Measured::exact(0.0)).unwrap();
    assert_eq!(r.value, 0.0);
    let r = plasma_frequency_u(&s, Measured::new(1e18, 6e17).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(r.warning.unwrap().input, "electron_density");
    // the cut-off without collisions: eps = 0, the derivative of the index is not finite
    let nc = critical_electron_density(1e9).unwrap();
    let r = plasma_refractive_index_u(
        &s,
        Measured::new(nc, nc * 0.01).unwrap(),
        Measured::exact(1e9),
        Measured::exact(0.0),
    );
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        debye_length_propagate(&s, &[5000.0, 1e18], &[1.0, 1e17], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        debye_length_propagate(&s, &[5000.0, 1e18], &[-1.0, 1e17], None),
        Err(UncertainError::BadStdDev { .. })
    ));
    let mut e = Settings::DEFAULT;
    e.vacuum_permittivity = Measured::exact(8.854_187_818_8e-12);
    e.constants.electron_mass = Measured::exact(9.109_383_713_9e-31);
    assert_eq!(
        plasma_frequency_u(&e, Measured::exact(1e18))
            .unwrap()
            .std_dev,
        0.0
    );
    let u = plasma_frequency_u(&s, Measured::exact(1e18)).unwrap();
    assert!(u.std_dev > 0.0 && u.std_dev / u.value < 1e-9);
}

/// A small generator with a fixed seed (xorshift64*) and Box-Muller normal draws.
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let v = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        unit53(v)
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn mc<F: Fn(&[f64]) -> f64>(f: F, x: &[f64], sd: &[f64], corr: Option<f64>, seed: u64) -> f64 {
    let mut rng = Rng(seed);
    let n = 20000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let mut d: Vec<f64> = (0..x.len()).map(|_| rng.normal()).collect();
        if let Some(r) = corr {
            d[1] = r * d[0] + (1.0 - r * r).sqrt() * d[1];
        }
        let v: Vec<f64> = x
            .iter()
            .zip(sd)
            .zip(&d)
            .map(|((a, b), c)| a + b * c)
            .collect();
        let y = f(&v);
        s += y;
        s2 += y * y;
    }
    let m = s / f64::from(n);
    (s2 / f64::from(n) - m * m).sqrt()
}

#[test]
fn monte_carlo_with_a_fixed_seed() {
    let mut e = Settings::DEFAULT;
    e.vacuum_permittivity = Measured::exact(8.854_187_818_8e-12);
    e.constants.electron_mass = Measured::exact(9.109_383_713_9e-31);
    let u = plasma_frequency_u(&e, Measured::new(1e18, 3e16).unwrap()).unwrap();
    let m = mc(
        |v| plasma_frequency(v[0]).unwrap(),
        &[1e18],
        &[3e16],
        None,
        11,
    );
    assert!(rel(u.std_dev, m) < 0.03, "{} {}", u.std_dev, m);
    // Debye length with correlated inputs (r = 0.6)
    let r = [[1.0, 0.6], [0.6, 1.0]];
    let p = debye_length_propagate(&e, &[6000.0, 1e18], &[300.0, 5e16], Some(&r)).unwrap();
    let m = mc(
        |v| debye_length(v[0], v[1]).unwrap(),
        &[6000.0, 1e18],
        &[300.0, 5e16],
        Some(0.6),
        12,
    );
    assert!(
        rel(p.output.std_dev, m) < 0.03,
        "{} {}",
        p.output.std_dev,
        m
    );
    let u = plasma_attenuation_db_per_m_u(
        &e,
        Measured::new(1e17, 5e15).unwrap(),
        Measured::new(2.2875e9, 2e7).unwrap(),
        Measured::new(1e9, 5e7).unwrap(),
    )
    .unwrap();
    let m = mc(
        |v| plasma_attenuation_db_per_m(v[0], v[1], v[2]).unwrap(),
        &[1e17, 2.2875e9, 1e9],
        &[5e15, 2e7, 5e7],
        None,
        13,
    );
    assert!(rel(u.std_dev, m) < 0.03, "{} {}", u.std_dev, m);
}
