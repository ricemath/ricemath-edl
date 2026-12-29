//! Tests of spec/settings.md section 6 and of spec/uncertainty.md for the types.

use ricemath_edl::{
    Budget, ConfigErrorKind, Constants, Error, Measured, Settings, Unavailable, Uncertain,
    UncertainError, Warning, WarningKind, linear_from_log10, log10_from_linear,
};

#[test]
fn error_ranges_name_the_wrong_text() {
    let t = "edl:\n  constants.speed_of_light: fast\n";
    let e = dflt().apply_yaml(t).unwrap_err();
    assert_eq!((e.kind, e.line), (ConfigErrorKind::BadNumber, 2));
    assert_eq!(&t[e.start as usize..e.end as usize], "fast");
    let t = "edl:\n  constants.gravity: 1\n";
    let e = dflt().apply_yaml(t).unwrap_err();
    assert_eq!(&t[e.start as usize..e.end as usize], "constants.gravity");
    let t = "RICEMATH_EDL_NOPE=1\n";
    let e = dflt().apply_env_text(t).unwrap_err();
    assert_eq!(
        (e.kind, e.line, e.start, e.end),
        (ConfigErrorKind::UnknownKey, 1, 0, 17)
    );
}

#[test]
fn every_error_kind_is_reachable() {
    let cases: [(&str, ConfigErrorKind); 8] = [
        ("edl:\n  constants: nope\n", ConfigErrorKind::UnknownSet),
        (
            "edl:\n  constants.parsec: -1\n",
            ConfigErrorKind::OutOfRange,
        ),
        (
            "edl:\n  constants.parsec_sd: -1\n",
            ConfigErrorKind::NegativeStdDev,
        ),
        ("edl:\n  constants.parsec\n", ConfigErrorKind::BadSyntax),
        (
            "edl:\n  constants:\n    set:\n      a: 1\n",
            ConfigErrorKind::TooDeep,
        ),
        (
            "edl:\n  constants.parsec: 1\n  constants.parsec: 2\n",
            ConfigErrorKind::DuplicateKey,
        ),
        ("edl:\nedl:\n", ConfigErrorKind::DuplicateSection),
        (
            "edl:\n  constants.parsec: [1]\n",
            ConfigErrorKind::NotSupported,
        ),
    ];
    for (t, k) in cases {
        assert_eq!(dflt().apply_yaml(t).unwrap_err().kind, k, "{t}");
    }
}

#[test]
fn rejected_forms() {
    for t in [
        "edl:\n  constants.parsec: inf\n",
        "edl:\n  constants.parsec: 1 2\n",
        "edl:\n  constants.parsec: &a 1\n",
        "edl:\n  constants.parsec: 'x\n",
        "edl:\n  constants.parsec: |\n",
    ] {
        assert!(dflt().apply_yaml(t).is_err(), "{t}");
    }
}

#[test]
fn accepted_forms() {
    let mut s = Settings::DEFAULT;
    assert_eq!(s.apply_yaml("").unwrap(), 0);
    assert_eq!(s.apply_yaml("edl:\n").unwrap(), 0);
    let n = s
        .apply_yaml("edl:\n  constants:\n    set: codata2022_iau2015\n    parsec: 3e16\n    parsec_sd: 1e10\n")
        .unwrap();
    assert_eq!(n, 3);
    assert_eq!(s.get("constants.parsec").unwrap().std_dev(), 1e10);
    assert!(!s.apply_env_var("OTHER", "1").unwrap());
    assert!(
        s.apply_env_var("RICEMATH_EDL_CONSTANTS__PARSEC_SD", "5")
            .unwrap()
    );
    assert_eq!(s.get("constants.parsec").unwrap().value(), 3e16);
    assert_eq!(s.get("constants.parsec_sd").unwrap().value(), 5.0);
    assert!(
        s.apply_env_var("RICEMATH_EDL_CONSTANTS__PARSEC", "-5")
            .is_err()
    );
}

#[test]
fn error_leaves_settings_unchanged() {
    let mut s = Settings::DEFAULT;
    assert!(
        s.apply_yaml("edl:\n  constants.parsec: 3e16\n  constants.bad: 1\n")
            .is_err()
    );
    assert_eq!(s, Settings::DEFAULT);
}

#[test]
fn written_text_round_trips() {
    let a = Settings::DEFAULT;
    assert_eq!(Settings::from_yaml(&a.yaml().to_string()).unwrap(), a);
    let mut b = a;
    b.set("constants.parsec", Measured::new(3.1e16, 1e12).unwrap())
        .unwrap();
    b.set("constants.speed_of_light_sd", Measured::exact(0.5))
        .unwrap();
    assert_eq!(Settings::from_yaml(&b.yaml().to_string()).unwrap(), b);
}

#[test]
fn fingerprint_follows_the_values() {
    let a = Settings::DEFAULT;
    let mut b = a;
    assert_eq!(a.fingerprint(), b.fingerprint());
    b.set("constants.parsec", Measured::exact(3e16)).unwrap();
    assert_ne!(a.fingerprint(), b.fingerprint());
}

#[test]
fn access_by_name() {
    let mut s = Settings::DEFAULT;
    assert!(s.get("constants").is_none());
    assert_eq!(
        s.set("constants", Measured::exact(1.0)).unwrap_err().kind,
        ConfigErrorKind::UnknownKey
    );
    assert_eq!(
        s.set_named("constants", "x").unwrap_err().kind,
        ConfigErrorKind::UnknownSet
    );
    assert_eq!(
        s.set_named("parsec", "x").unwrap_err().kind,
        ConfigErrorKind::UnknownKey
    );
    s.set("constants.parsec", Measured::exact(1.0)).unwrap();
    s.set_named("constants", "codata2022_iau2015").unwrap();
    assert_eq!(s, Settings::DEFAULT);
    s.constants.parsec = Measured::exact(f64::NAN);
    assert_eq!(s.validate().unwrap_err().kind, ConfigErrorKind::OutOfRange);
}

#[test]
fn solar_mass_follows_the_parameter() {
    let m = Constants::CODATA2022_IAU2015.solar_mass();
    assert!((m.value() / 1.988_409_870_698_051e30 - 1.0).abs() < 1e-12);
    let rel = Constants::CODATA2022_IAU2015.gravitational_constant;
    assert!((m.std_dev() / m.value() - rel.std_dev() / rel.value()).abs() < 1e-18);
}

#[test]
fn uncertain_types() {
    assert!(Measured::new(1.0, f64::NAN).is_err());
    assert!(Measured::new(1.0, f64::INFINITY).is_err());
    assert!(Measured::new(f64::NAN, 1.0).is_ok());
    let w = Warning {
        kind: WarningKind::OutsideCalibration,
        input: "x",
    };
    assert_eq!(w.to_string(), "outside_calibration: x");
    let u = Uncertain {
        value: 1.0,
        std_dev: 0.5,
        warning: Some(w),
    };
    assert_eq!(u.to_string(), "1 +/- 0.5 (warning: outside_calibration: x)");
    assert_eq!(Unavailable { reason: "r" }.to_string(), "unavailable: r");
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadCorrelation {
            reason: "is not symmetric"
        }
        .to_string(),
        "correlation matrix is not symmetric"
    );
    assert_eq!(
        UncertainError::from(Error::NotFinite { argument: "a" }).to_string(),
        Error::NotFinite { argument: "a" }.to_string()
    );
    let b = Budget {
        value: 1.0,
        from_inputs: 0.0,
        from_settings: 0.0,
        scatter: 0.0,
        total: 0.0,
        warning: None,
    };
    assert_eq!(b.total, 0.0);
}

#[test]
fn log_helpers() {
    let (v, lo, hi) = linear_from_log10(Measured::new(3.0, 0.3).unwrap());
    assert!((v - 1000.0).abs() < 1e-9);
    assert!(lo < v && v < hi);
    let m = log10_from_linear(Measured::new(100.0, 10.0).unwrap()).unwrap();
    assert!((m.value() - 2.0).abs() < 1e-12);
    assert!((m.std_dev() - 0.1 / core::f64::consts::LN_10).abs() < 1e-12);
    assert!(log10_from_linear(Measured::exact(0.0)).is_err());
}

fn dflt() -> Settings {
    Settings::DEFAULT
}
