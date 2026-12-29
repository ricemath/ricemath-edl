//! Tests of the module `batch`: each element equals the plain function bit for bit.
//! Rows come from the fixture files of the generators in tools/oracle (tests/data/*.tsv).

use ricemath_edl::batch::*;
use ricemath_edl::heating::{SUTTON_GRAVES_MARS, TR_R376_AIR, convective_heat_flux};
use ricemath_edl::{Error, Settings, entry, parachute, plasma};
use std::fs;

type Plain = fn(&[f64]) -> Result<f64, Error>;
type Batch = fn(&[&[f64]], &mut [f64]) -> BatchResult;

struct Case {
    name: &'static str,
    plain: Plain,
    batch: Batch,
    rows: Vec<Vec<f64>>,
}

fn fixture(file: &str, key: &str) -> Vec<Vec<f64>> {
    let text = fs::read_to_string(format!(
        "{}/tests/data/{file}.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let rows: Vec<Vec<f64>> = text
        .lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c[0] == key).then(|| c[1].split(',').map(|x| x.parse().unwrap()).collect())
        })
        .collect();
    assert!(!rows.is_empty(), "no fixture row {key}");
    rows
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            name: "ballistic_entry_speed",
            plain: |v| entry::ballistic_entry_speed(v[0], v[1], v[2], v[3], v[4]),
            batch: |s, o| ballistic_entry_speed_batch(s[0], s[1], s[2], s[3], s[4], o),
            rows: fixture("entry_dynamics", "ballistic_entry_speed"),
        },
        Case {
            name: "convective_heat_flux_air",
            plain: |v| convective_heat_flux(v[0], v[1], v[2], &TR_R376_AIR),
            batch: |s, o| convective_heat_flux_batch(&TR_R376_AIR, s[0], s[1], s[2], o),
            rows: fixture("heating", "convective_air"),
        },
        Case {
            name: "convective_heat_flux_mars",
            plain: |v| convective_heat_flux(v[0], v[1], v[2], &SUTTON_GRAVES_MARS),
            batch: |s, o| convective_heat_flux_batch(&SUTTON_GRAVES_MARS, s[0], s[1], s[2], o),
            rows: fixture("heating", "convective_mars"),
        },
        Case {
            name: "plasma_attenuation_db_per_m",
            plain: |v| {
                plasma::plasma_attenuation_db_per_m_with(&Settings::DEFAULT, v[0], v[1], v[2])
            },
            batch: |s, o| {
                plasma_attenuation_db_per_m_batch(&Settings::DEFAULT, s[0], s[1], s[2], o)
            },
            rows: fixture("plasma", "plasma_attenuation_db_per_m"),
        },
        Case {
            name: "plasma_frequency",
            plain: |v| plasma::plasma_frequency_with(&Settings::DEFAULT, v[0]),
            batch: |s, o| plasma_frequency_batch(&Settings::DEFAULT, s[0], o),
            rows: fixture("plasma", "plasma_frequency"),
        },
        Case {
            name: "descent_rate",
            plain: |v| parachute::descent_rate(v[0], v[1], v[2], v[3]),
            batch: |s, o| descent_rate_batch(s[0], s[1], s[2], s[3], o),
            rows: fixture("parachute", "descent_rate"),
        },
        Case {
            name: "drag_area_for_rate",
            plain: |v| parachute::drag_area_for_rate(v[0], v[1], v[2], v[3]),
            batch: |s, o| drag_area_for_rate_batch(s[0], s[1], s[2], s[3], o),
            rows: fixture("parachute", "drag_area_for_rate"),
        },
        Case {
            name: "canopy_diameter",
            plain: |v| parachute::canopy_diameter(v[0], v[1]),
            batch: |s, o| canopy_diameter_batch(s[0], s[1], o),
            rows: fixture("parachute", "canopy_diameter"),
        },
        Case {
            name: "filling_time",
            plain: |v| parachute::filling_time(v[0], v[1], v[2]),
            batch: |s, o| filling_time_batch(s[0], s[1], s[2], o),
            rows: fixture("parachute", "filling_time"),
        },
    ]
}

/// Build `len` rows: the fixture rows with a small scale step so that the elements differ.
fn make_rows(case: &Case, len: usize) -> Vec<Vec<f64>> {
    (0..len)
        .map(|i| {
            let base = &case.rows[i % case.rows.len()];
            let step = u32::try_from(i / case.rows.len()).unwrap();
            let k = 1.0 + f64::from(step) * 1e-4;
            base.iter().map(|x| x * k).collect()
        })
        .collect()
}

/// Run the batch and compare each element with the plain function by bits. Returns the batch result.
fn check(case: &Case, rows: &[Vec<f64>]) -> BatchResult {
    let n = case.rows[0].len();
    let columns: Vec<Vec<f64>> = (0..n)
        .map(|k| rows.iter().map(|r| r[k]).collect())
        .collect();
    let slices: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let mut out = vec![1.5; rows.len()];
    let got = (case.batch)(&slices, &mut out);
    let mut first = None;
    for (i, row) in rows.iter().enumerate() {
        match (case.plain)(row) {
            Ok(x) => assert_eq!(out[i].to_bits(), x.to_bits(), "{} element {i}", case.name),
            Err(e) => {
                assert!(out[i].is_nan(), "{} element {i} must be NaN", case.name);
                first.get_or_insert(ElementError { index: i, error: e });
            }
        }
    }
    assert_eq!(got, Ok(first), "{}", case.name);
    got
}

#[test]
fn fixture_rows_equal_the_plain_function() {
    for case in cases() {
        for row in &case.rows {
            assert_eq!(
                check(&case, core::slice::from_ref(row)),
                Ok(None),
                "{}",
                case.name
            );
        }
    }
}

#[test]
fn lengths_around_the_chunk_size() {
    for case in cases() {
        for len in [0, 1, 63, 64, 65, 200] {
            let rows = make_rows(&case, len);
            assert_eq!(check(&case, &rows), Ok(None), "{} length {len}", case.name);
        }
    }
}

#[test]
fn bad_value_in_one_element_only() {
    for case in cases() {
        for len in [1, 65, 200] {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0] {
                for at in [0, len / 2, len - 1] {
                    let mut rows = make_rows(&case, len);
                    rows[at][0] = bad;
                    let got = check(&case, &rows);
                    // The other elements stay valid and keep their results.
                    if let Ok(Some(e)) = got {
                        assert_eq!(e.index, at, "{} bad {bad}", case.name);
                    }
                }
            }
        }
    }
}

#[test]
fn invalid_element_gives_nan_and_first_index() {
    let case = &cases()[5]; // descent_rate
    let mut rows = make_rows(case, 100);
    rows[70][0] = f64::NAN;
    rows[10][2] = -1.0;
    let got = check(case, &rows).unwrap().unwrap();
    assert_eq!(got.index, 10);
    assert!(matches!(
        got.error,
        Error::OutOfRange {
            argument: "density"
        }
    ));
}

#[test]
fn each_length_error() {
    let a = [1.0; 4];
    let short = [1.0; 3];
    let mut out = [0.0; 4];
    let mut out3 = [0.0; 3];
    let mismatch = |argument, found| {
        Err(BatchError::LengthMismatch {
            argument,
            expected: 4,
            found,
        })
    };
    assert_eq!(
        descent_rate_batch(&short, &a, &a, &a, &mut out),
        mismatch("mass", 3)
    );
    assert_eq!(
        descent_rate_batch(&a, &short, &a, &a, &mut out),
        mismatch("gravity", 3)
    );
    assert_eq!(
        descent_rate_batch(&a, &a, &short, &a, &mut out),
        mismatch("density", 3)
    );
    assert_eq!(
        descent_rate_batch(&a, &a, &a, &short, &mut out),
        mismatch("drag_area", 3)
    );
    // A result slice that is too short: the input slices are the wrong ones.
    assert_eq!(
        descent_rate_batch(&a, &a, &a, &a, &mut out3),
        Err(BatchError::LengthMismatch {
            argument: "mass",
            expected: 3,
            found: 4
        })
    );
    // Nothing is written when a length is wrong.
    let mut out = [7.0; 4];
    assert!(filling_time_batch(&a, &short, &a, &mut out).is_err());
    assert_eq!(out, [7.0; 4]);
    assert!(plasma_frequency_batch(&Settings::DEFAULT, &short, &mut out).is_err());
    assert!(
        BatchError::LengthMismatch {
            argument: "x",
            expected: 1,
            found: 2
        }
        .to_string()
        .contains("`x`")
    );
}

#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
