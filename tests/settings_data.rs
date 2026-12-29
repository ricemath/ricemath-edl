//! The data files of `spec/` compared with the code (a test of the repository; not in the package).

use ricemath_edl::{Settings, named_set_value};
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .skip(1)
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

#[test]
fn constants_equal_their_rows() {
    let r = rows(&read("spec/constants.tsv"));
    assert_eq!(r.len(), 17);
    for row in &r {
        let v = named_set_value(&row[0], &row[1]).unwrap_or_else(|| panic!("missing {}", row[1]));
        assert_eq!(
            v.value().to_bits(),
            row[2].parse::<f64>().unwrap().to_bits(),
            "{}",
            row[1]
        );
        assert_eq!(
            v.std_dev().to_bits(),
            row[3].parse::<f64>().unwrap().to_bits(),
            "{} sd",
            row[1]
        );
        assert_eq!(
            Settings::DEFAULT.get(&format!("constants.{}", row[1])),
            Some(v)
        );
    }
}

#[test]
fn info_equals_settings_rows() {
    let r = rows(&read("spec/settings.tsv"));
    let info = Settings::info();
    assert_eq!(r.len(), info.len());
    for (row, i) in r.iter().zip(info) {
        assert_eq!(row[0], i.key);
        assert_eq!(row[4], i.unit);
        assert_eq!(row[7], i.citation);
        assert_eq!(row[8], i.locator);
        assert_eq!(row[9], i.text);
    }
}

#[test]
fn shipped_sets_equal_their_rows() {
    let r = rows(&read("spec/calibrations/shipped.tsv"));
    assert_eq!(r.len(), 39);
    for row in &r {
        let v = named_set_value(&row[0], &row[1])
            .unwrap_or_else(|| panic!("missing {} {}", row[0], row[1]));
        assert_eq!(
            v.value().to_bits(),
            row[2].parse::<f64>().unwrap().to_bits(),
            "{} {}",
            row[0],
            row[1]
        );
        assert_eq!(
            v.std_dev().to_bits(),
            row[3].parse::<f64>().unwrap().to_bits(),
            "{} {} sd",
            row[0],
            row[1]
        );
    }
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

#[test]
fn config_cases() {
    let text = read("spec/config_cases.tsv");
    let mut cases = 0;
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let cols: Vec<&str> = l.split('\t').collect();
        let (id, form, input, expect) = (cols[0], cols[1], unescape(cols[2]), cols[3]);
        let checks = cols.get(4).copied().unwrap_or("");
        let mut settings = Settings::DEFAULT;
        let result = if form == "yaml" {
            settings.apply_yaml(&input)
        } else {
            settings.apply_env_text(&input)
        };
        let mut words = expect.split(' ');
        match (words.next().unwrap(), result) {
            ("ok", Ok(k)) => assert_eq!(k, words.next().unwrap().parse::<usize>().unwrap(), "{id}"),
            ("error", Err(e)) => {
                assert_eq!(format!("{:?}", e.kind), words.next().unwrap(), "{id}");
                assert_eq!(
                    e.line,
                    words.next().unwrap().parse::<u32>().unwrap(),
                    "{id}"
                );
            }
            (_, r) => panic!("{id}: unexpected result {r:?}"),
        }
        for check in checks.split(';').filter(|chk| !chk.is_empty()) {
            let (key, vals) = check.split_once('=').unwrap();
            let (v, sd) = vals.split_once(' ').unwrap();
            let got = settings.get(key).unwrap();
            assert_eq!(got.value(), v.parse::<f64>().unwrap(), "{id} {key}");
            assert_eq!(got.std_dev(), sd.parse::<f64>().unwrap(), "{id} {key} sd");
        }
        cases += 1;
    }
    assert_eq!(cases, 41);
}
