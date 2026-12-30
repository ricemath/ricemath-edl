//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_edl::entry::*;
use ricemath_edl::heating::*;
use ricemath_edl::parachute::*;
use ricemath_edl::plasma::*;
use ricemath_edl::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn entry_calls() -> Vec<(&'static str, String)> {
    pins! {
        ballistic_coefficient(137.3, 1.37, 0.731);
        ballistic_entry_speed(11_234.5, -0.1134, 3.7e-3, 7213.0, 317.9);
        ballistic_peak_deceleration(10_987.6, -0.1171, 7213.0);
        ballistic_peak_deceleration_g(10_987.6, -0.1171, 7213.0);
        ballistic_peak_density(317.9, -0.1171, 7213.0);
        ballistic_peak_speed(10_987.6);
        glide_speed(6_471_013.0, 9.53, 2.9e-3, 301.7, 1.23, 0.17);
        glide_range(6_471_013.0, 9.53, 6_123.7, 1.23);
    }
    .to_vec()
}

fn heating_calls() -> Vec<(&'static str, String)> {
    pins! {
        convective_heat_flux(1.3e-4, 5_123.7, 0.93, &SUTTON_GRAVES_MARS);
        convective_heat_flux_enthalpy(101_325.7, 0.93, 1.07e7, 3.1e5, &TR_R376_AIR);
        mixture_coefficient(&[(TR_R376_CO2, 0.37), (TR_R376_N2, 0.63)]);
        newtonian_velocity_gradient(0.53, 1.07e5, 311.0, 0.47);
        fay_riddell_heat_flux(0.0113, 1.1e-4, 1.07, 1.3e-4, 2.1e7, 1.1e6, 1.3e7, 0.71, 1.4, 5_123.7);
        radiative_heat_flux_venus(2.1e-3, 11_234.5, 0.53);
        radiative_equilibrium_temperature(1.07e6, 0.83);
        ablated_mass_per_area(3.07e7, 1.3e7);
        recession_depth(3.07e7, 1.3e7, 1537.0);
        shock_standoff_ratio(2.3, 0.53, 0.07);
    }
    .to_vec()
}

fn parachute_calls() -> Vec<(&'static str, String)> {
    let limits = DeploymentLimits {
        mach_min: 0.53,
        mach_max: 2.27,
        dynamic_pressure_min: 307.0,
        dynamic_pressure_max: 811.0,
    };
    pins! {
        descent_rate(101.7, 9.81, 1.23, 4.13);
        drag_area_for_rate(101.7, 9.81, 1.23, 5.17);
        canopy_diameter(4.13, 0.83);
        filling_time(8.3, 10.7, 41.3);
        opening_load(531.0, 4.13, 1.43, 0.87);
        opening_load_g(531.0, 4.13, 1.43, 0.87, 101.7);
        within_deployment_limits(1.73, 517.0, &limits);
        wind_drift(&[1013.0, 507.0], &[5.3, 4.1], &[10.7, 6.1], &[1.3, -2.3]);
        landing_ellipse(&[[4.3, 0.7], [0.7, 1.3]], 1.7);
    }
    .to_vec()
}

fn plasma_calls() -> Vec<(&'static str, String)> {
    pins! {
        ionization_fraction(8123.0, 10_137.0, 14.534, 2.27);
        electron_density(8123.0, 10_137.0, 14.534, 2.27);
        plasma_frequency(1.37e17);
        critical_electron_density(1.5754e9);
        debye_length(6073.0, 1.3e18);
        plasma_refractive_index(1.3e17, 2.2875e9, 1.1e9);
        plasma_attenuation_db_per_m(1.3e17, 2.2875e9, 1.1e9);
        layer_attenuation_db(1.3e17, 2.2875e9, 1.1e9, 0.13);
        is_blacked_out(1.3e17, 1575.42e6);
    }
    .to_vec()
}

fn settings_calls() -> Vec<(&'static str, String)> {
    let key = "constants.gravitational_constant";
    pins! {
        { let mut s = Settings::DEFAULT; s.set_fraction(key, 7, 3).map(|()| s.get(key)) };
        { let mut s = Settings::DEFAULT; s.set(key, Measured::exact(6.7e-11)).map(|()| s.fingerprint()) };
        { let mut s = Settings::DEFAULT; s.apply_yaml("constants.gravitational_constant: 6.7e-11\n").map(|n| (n, s.get(key))) };
        { let mut s = Settings::DEFAULT; s.apply_env_var("HOME", "x") };
        Settings::DEFAULT.validate();
        Settings::DEFAULT.fingerprint();
        Settings::DEFAULT.yaml().to_string();
        Settings::DEFAULT.get(key);
        Settings::info().len();
        { let mut s = Settings::DEFAULT; s.set_named("constants.set", "codata2022_iau2015").map(|()| s.fingerprint()) };
        { let mut s = Settings::DEFAULT; s.apply_env_text("RICEMATH_EDL_X=1\n") };
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [
        entry_calls(),
        heating_calls(),
        parachute_calls(),
        plasma_calls(),
        settings_calls(),
    ]
    .concat()
    {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
