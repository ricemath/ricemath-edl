//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_edl::entry::*;
use ricemath_edl::heating::*;
use ricemath_edl::parachute::*;
use ricemath_edl::plasma::*;
use ricemath_edl::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, a, false, call);
}

/// As `run`, for a function whose documentation permits NaN as an input. Use it only with a reason in a comment.
fn run_nan_ok<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, a, true, call);
}

fn check<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    nan_ok: bool,
    call: impl FnOnce() -> Result<R, E>,
) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            nan_ok || !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn entry_edges() {
    sweeps! {
        // name(argument = good value, ...) => call;
        ballistic_coefficient(m = 100.0, c = 1.5, a = 0.8) => ballistic_coefficient(m, c, a);
        ballistic_entry_speed(v = 11_000.0, g = -0.1134, d = 1.0e-3, h = 7200.0, b = 300.0)
            => ballistic_entry_speed(v, g, d, h, b);
        ballistic_peak_deceleration(v = 11_000.0, g = -0.1134, h = 7200.0)
            => ballistic_peak_deceleration(v, g, h);
        ballistic_peak_deceleration_g(v = 11_000.0, g = -0.1134, h = 7200.0)
            => ballistic_peak_deceleration_g(v, g, h);
        ballistic_peak_density(b = 300.0, g = -0.1134, h = 7200.0)
            => ballistic_peak_density(b, g, h);
        ballistic_peak_speed(v = 11_000.0) => ballistic_peak_speed(v);
        glide_speed(r = 6_471_000.0, g = 9.5, d = 1.0e-3, b = 300.0, l = 1.2, k = 0.1)
            => glide_speed(r, g, d, b, l, k);
        glide_range(r = 6_471_000.0, g = 9.5, v = 6000.0, l = 1.2) => glide_range(r, g, v, l);
    }
}

#[test]
fn heating_edges() {
    sweeps! {
        convective_heat_flux(d = 1.0e-4, v = 5000.0, r = 1.0)
            => convective_heat_flux(d, v, r, &SUTTON_GRAVES_MARS);
        convective_heat_flux_enthalpy(p = 101_325.0, r = 1.0, h = 1.0e7, w = 0.0)
            => convective_heat_flux_enthalpy(p, r, h, w, &TR_R376_AIR);
        mixture_coefficient(a = 0.3, b = 0.7)
            => mixture_coefficient(&[(TR_R376_CO2, a), (TR_R376_N2, b)]);
        newtonian_velocity_gradient(r = 0.5, p = 1.0e5, q = 0.0, d = 0.5)
            => newtonian_velocity_gradient(r, p, q, d);
        fay_riddell_heat_flux(a = 0.01, b = 1.0e-4, c = 1.0, d = 1.0e-4, e = 2.0e7, f = 1.0e6,
            g = 1.0e7, h = 0.71, i = 1.4, j = 5000.0)
            => fay_riddell_heat_flux(a, b, c, d, e, f, g, h, i, j);
        radiative_heat_flux_venus(d = 2.0e-3, v = 11_000.0, r = 0.5)
            => radiative_heat_flux_venus(d, v, r);
        radiative_equilibrium_temperature(q = 1.0e6, e = 0.85)
            => radiative_equilibrium_temperature(q, e);
        ablated_mass_per_area(q = 3.0e7, h = 1.0e7) => ablated_mass_per_area(q, h);
        recession_depth(q = 3.0e7, h = 1.0e7, d = 1500.0) => recession_depth(q, h, d);
        shock_standoff_ratio(m = 2.0, a = 0.5, b = 0.1) => shock_standoff_ratio(m, a, b);
    }
}

#[test]
fn parachute_edges() {
    sweeps! {
        descent_rate(m = 100.0, g = 9.8, d = 1.2, a = 4.0) => descent_rate(m, g, d, a);
        drag_area_for_rate(m = 100.0, g = 9.8, d = 1.2, r = 5.0) => drag_area_for_rate(m, g, d, r);
        canopy_diameter(a = 4.0, c = 0.8) => canopy_diameter(a, c);
        filling_time(k = 8.0, d = 10.0, v = 40.0) => filling_time(k, d, v);
        opening_load(q = 500.0, a = 4.0, x = 1.5, r = 0.8) => opening_load(q, a, x, r);
        opening_load_g(q = 500.0, a = 4.0, x = 1.5, r = 0.8, m = 100.0)
            => opening_load_g(q, a, x, r, m);
        within_deployment_limits(m = 1.5, q = 500.0, lo = 0.5, hi = 2.2)
            => within_deployment_limits(m, q, &DeploymentLimits {
                mach_min: lo, mach_max: hi, dynamic_pressure_min: lo * 100.0, dynamic_pressure_max: hi * 400.0 });
        wind_drift(h = 1000.0, v = 5.0, e = 10.0, n = 1.0)
            => wind_drift(&[h, h], &[v, v], &[e, e], &[n, n]);
        landing_ellipse(a = 4.0, b = 1.0, c = 0.5, k = 1.0)
            => landing_ellipse(&[[a, c], [c, b]], k);
    }
}

#[test]
fn plasma_edges() {
    sweeps! {
        ionization_fraction(t = 8000.0, p = 10_000.0, e = 14.534, z = 2.25)
            => ionization_fraction(t, p, e, z);
        electron_density(t = 8000.0, p = 10_000.0, e = 14.534, z = 2.25)
            => electron_density(t, p, e, z);
        plasma_frequency(n = 1.0e17) => plasma_frequency(n);
        critical_electron_density(f = 1.5754e9) => critical_electron_density(f);
        debye_length(t = 6000.0, n = 1.0e18) => debye_length(t, n);
        plasma_refractive_index(n = 1.0e17, f = 2.2875e9, c = 1.0e9)
            => plasma_refractive_index(n, f, c);
        plasma_attenuation_db_per_m(n = 1.0e17, f = 2.2875e9, c = 1.0e9)
            => plasma_attenuation_db_per_m(n, f, c);
        layer_attenuation_db(n = 1.0e17, f = 2.2875e9, c = 1.0e9, t = 0.1)
            => layer_attenuation_db(n, f, c, t);
        is_blacked_out(n = 1.0e17, f = 1575.42e6) => is_blacked_out(n, f);
    }
}

/// Empty lists and lists of a wrong length.
#[test]
fn wrong_lengths() {
    assert!(wind_drift(&[], &[], &[], &[]).is_err(), "wind_drift: empty");
    assert!(
        wind_drift(&[1.0, 2.0], &[1.0], &[1.0, 1.0], &[1.0, 1.0]).is_err(),
        "wind_drift: lengths"
    );
    assert!(
        mixture_coefficient(&[]).is_err(),
        "mixture_coefficient: empty"
    );
}

/// The methods of `Settings` with a number or a text.
#[test]
fn settings_edges() {
    let key = Settings::info()[0].key;
    for x in SPECIAL {
        let mut s = Settings::DEFAULT;
        run("set", &[x], || s.set(key, Measured::exact(x)));
        // NaN is permitted for the value: the documentation of `Measured::new` says the function that receives
        // the value checks its range. The standard deviation is checked, so NaN there is an error.
        run_nan_ok("Measured::new", &[x], || {
            Measured::new(x, 1.0).map(|m| m.std_dev())
        });
        run("Measured::new", &[x], || Measured::new(1.0, x));
    }
    for (num, den) in [
        (0, 0),
        (0, 1),
        (1, 0),
        (-1, 1),
        (i64::MIN, -1),
        (i64::MAX, i64::MIN),
        (1, i64::MAX),
    ] {
        let mut s = Settings::DEFAULT;
        let r = catch_unwind(AssertUnwindSafe(|| s.set_fraction(key, num, den)));
        assert!(r.is_ok(), "panic in set_fraction({num}, {den})");
    }
    for text in ["", "\0", ":", "a: b: c", "-", "a: NaN", "a: 1e999"] {
        let mut s = Settings::DEFAULT;
        let r = catch_unwind(AssertUnwindSafe(|| {
            let _ = s.apply_yaml(text);
            let _ = s.apply_env_text(text);
            let _ = s.apply_env_var(text, text);
            let _ = s.get(text);
            let _ = s.set_named(text, text);
        }));
        assert!(r.is_ok(), "panic in the settings methods for {text:?}");
        assert!(s.validate().is_ok() || s.validate().is_err());
    }
    let _ = (
        Settings::from_yaml("").map(|s| s.fingerprint()),
        Settings::DEFAULT.yaml().to_string(),
    );
}
