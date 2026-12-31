//! Exact numbers: `exact::fraction`, the fixture of `tools/oracle/exact_numbers.py`, `set_fraction`,
//! the written text of `yaml()` and the check `tools/check_exact_numbers.py`.

// Repository tooling tests share this target, which is excluded from the crate package.
#[path = "../tools/lint/baseline_tests.rs"]
mod lint_baseline;

use ricemath_edl::exact::fraction;
use ricemath_edl::{ConfigErrorKind, Measured, Settings};
use std::fs;
use std::process::Command;

type Row = (String, Option<(i64, i64)>, u64);

/// False, after a SKIP line, when `program` cannot be started. The gate sets `RICEMATH_REPO_TESTS=1`,
/// and then a missing program is a failure.
fn available(program: &str) -> bool {
    match Command::new(program).arg("--version").output() {
        Ok(_) => true,
        Err(error) => {
            let repo = std::env::var("RICEMATH_REPO_TESTS").is_ok_and(|v| v == "1");
            assert!(!repo, "{program} cannot start: {error}");
            let _ = std::io::Write::write_fmt(
                &mut std::io::stdout(),
                format_args!("SKIP: {program} cannot start: {error}\n"),
            );
            false
        }
    }
}

fn fixture() -> Vec<Row> {
    let text = fs::read_to_string(format!(
        "{}/tests/fixtures/exact_numbers.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    text.lines()
        .skip(1)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let parts = (c[1] != "-").then(|| (c[1].parse().unwrap(), c[2].parse().unwrap()));
            (
                c[0].to_owned(),
                parts,
                u64::from_str_radix(c[3], 16).unwrap(),
            )
        })
        .collect()
}

const fn made(num: i64, den: i64) -> f64 {
    match fraction(num, den) {
        Some(v) => v,
        None => panic!("refused"),
    }
}

const THIRD: f64 = made(1, 3);
const R743: f64 = made(743, 336);

#[test]
fn fraction_has_the_bits_of_each_line() {
    let rows = fixture();
    assert_eq!(rows.len(), 16);
    for (id, parts, bits) in rows {
        if let Some((p, q)) = parts {
            assert_eq!(fraction(p, q).unwrap().to_bits(), bits, "{id}");
        }
    }
}

#[test]
fn const_item_has_the_same_bits() {
    let rows = fixture();
    let bits = |id: &str| rows.iter().find(|r| r.0 == id).unwrap().2;
    assert_eq!(THIRD.to_bits(), bits("third"));
    assert_eq!(R743.to_bits(), bits("743_336"));
}

#[test]
fn computed_constants_have_the_bits_of_the_generator() {
    // A line that differs from the default would be left out here and named in the result.
    for (id, parts, bits) in fixture() {
        if parts.is_none() {
            let v = Settings::DEFAULT.get(&format!("constants.{id}")).unwrap();
            assert_eq!(v.value().to_bits(), bits, "{id}");
        }
    }
}

#[test]
fn fraction_refuses() {
    assert_eq!(fraction(1, 0), None);
    assert_eq!(fraction(1, -3), None);
    assert_eq!(fraction(i64::MIN, 1), None);
    assert_eq!(fraction(1, i64::MIN), None);
    assert_eq!(fraction((1 << 53) + 1, 1), None);
    assert_eq!(fraction(1, (1 << 53) + 1), None);
    assert_eq!(fraction(i64::MAX, i64::MAX), None);
    assert_eq!(fraction(-(1 << 53), 1), Some(-9_007_199_254_740_992.0));
}

#[test]
fn set_fraction_cases() {
    let k = "constants.gravitational_constant";
    let mut s = Settings::DEFAULT;
    s.set_fraction(k, 1, 3).unwrap();
    assert_eq!(s.get(k).unwrap(), Measured::exact(1.0 / 3.0));
    let before = s;
    assert_eq!(
        s.set_fraction(k, 1, 0).unwrap_err().kind,
        ConfigErrorKind::BadNumber
    );
    assert_eq!(
        s.set_fraction("constants.nope", 1, 3).unwrap_err().kind,
        ConfigErrorKind::UnknownKey
    );
    assert_eq!(
        s.set_fraction(k, -1, 3).unwrap_err().kind,
        ConfigErrorKind::OutOfRange
    );
    assert_eq!(s, before);
}

fn written(value: f64) -> String {
    let mut s = Settings::DEFAULT;
    s.set("constants.parsec", Measured::exact(value)).unwrap();
    let text = s.yaml().to_string();
    let back = Settings::from_yaml(&text).unwrap();
    assert_eq!(back, s, "{text}");
    text.lines()
        .find(|l| l.contains("constants.parsec") || l.trim_start().starts_with("parsec:"))
        .unwrap()
        .to_owned()
}

#[test]
fn yaml_writes_fractions_and_decimals() {
    let t = |p: i64, q: i64| written(fraction(p, q).unwrap());
    assert!(t(1, 3).contains(": 1/3"), "{}", t(1, 3));
    assert!(t(743, 336).contains(": 743/336"));
    assert!(t(46, 25515).contains(": 46/25515"));
    assert!(written(0.1).contains(": 0.1"));
    assert!(written(6.91).contains(": 6.91"));
    let mut s = Settings::DEFAULT;
    s.set("constants.gravitational_constant", Measured::exact(0.2))
        .unwrap();
    s.set_fraction("constants.gravitational_constant", 1, 3)
        .unwrap();
    s.set("constants.gravitational_constant_sd", Measured::exact(0.5))
        .unwrap();
    let text = s.yaml().to_string();
    assert!(
        text.contains("gravitational_constant: 0.3333333333333333"),
        "{text}"
    );
    assert_eq!(Settings::from_yaml(&text).unwrap(), s);
}

#[test]
fn negative_fraction_is_written_as_decimal() {
    let mut s = Settings::DEFAULT;
    assert!(s.set_fraction("constants.parsec", -1, 5).is_err());
    // -1/5 is an integer-free value with 1 significant digit: a decimal text.
    assert_eq!(format!("{}", fraction(-1, 5).unwrap()), "-0.2");
}

#[test]
fn the_check_names_file_line_and_literal() {
    if !available("python3") {
        return;
    }
    let dir = std::env::temp_dir().join(format!("exact_check_{}", std::process::id()));
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("src/x.rs"),
        "fn f() -> f64 {\n    0.3333333333333333\n}\n",
    )
    .unwrap();
    let script = format!(
        "{}/tools/check_exact_numbers.py",
        env!("CARGO_MANIFEST_DIR")
    );
    let out = Command::new("python3")
        .args(["-I", &script])
        .current_dir(&dir)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    let msg = String::from_utf8_lossy(&out.stderr);
    assert!(
        (msg.contains("src/x.rs:2:") || msg.contains("src\\x.rs:2:"))
            && msg.contains("0.3333333333333333"),
        "{msg}"
    );
}
