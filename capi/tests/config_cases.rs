//! Each line of `spec/config_cases.tsv` through the C calls gives the same result as in Rust,
//! and each null pointer gives its status.
#![expect(
    clippy::multiple_unsafe_ops_per_block,
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    clippy::panic,
    reason = "each call is a plain call of an exported C function with pointers of locals; the test passes pointers of locals to the C functions; one test walks all the rows; a test stops on a wrong reference row"
)]
use core::mem::MaybeUninit;
use ricemath_edl::Settings;
use ricemath_edl_capi::*;

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

fn kind_code(name: &str) -> i32 {
    match name {
        "UnknownKey" => RM_EDL_CONFIG_UNKNOWN_KEY,
        "UnknownSet" => RM_EDL_CONFIG_UNKNOWN_SET,
        "BadNumber" => RM_EDL_CONFIG_BAD_NUMBER,
        "OutOfRange" => RM_EDL_CONFIG_OUT_OF_RANGE,
        "NegativeStdDev" => RM_EDL_CONFIG_NEGATIVE_STD_DEV,
        "BadSyntax" => RM_EDL_CONFIG_BAD_SYNTAX,
        "TooDeep" => RM_EDL_CONFIG_TOO_DEEP,
        "DuplicateKey" => RM_EDL_CONFIG_DUPLICATE_KEY,
        "DuplicateSection" => RM_EDL_CONFIG_DUPLICATE_SECTION,
        "NotSupported" => RM_EDL_CONFIG_NOT_SUPPORTED,
        other => panic!("kind {other}"),
    }
}

fn detail() -> RmEdlDetail {
    // SAFETY: `RmEdlDetail` is plain data; all-zero bytes are a valid value (null pointers, zeros).
    unsafe { MaybeUninit::zeroed().assume_init() }
}

fn default_settings() -> Settings {
    let mut s = MaybeUninit::<Settings>::uninit();
    let mut d = detail();
    // SAFETY: `s` has the size and alignment of `Settings`; `d` is writable.
    let r = unsafe { rm_edl_settings_default(s.as_mut_ptr(), &raw mut d) };
    assert_eq!(r, RM_EDL_OK);
    // SAFETY: the call above wrote the block.
    unsafe { s.assume_init() }
}

#[test]
fn config_cases_through_c() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../spec/config_cases.tsv"
    ))
    .unwrap();
    let mut cases = 0;
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let cols: Vec<&str> = l.split('\t').collect();
        let (id, form, input, expect) = (cols[0], cols[1], unescape(cols[2]), cols[3]);
        let checks = cols.get(4).copied().unwrap_or("");
        let mut s = default_settings();
        let mut d = detail();
        let mut applied = 12345usize;
        // SAFETY: all pointers are valid for the lengths given.
        let r = unsafe {
            if form == "yaml" {
                rm_edl_settings_apply_yaml(
                    &raw mut s,
                    input.as_ptr(),
                    input.len(),
                    &raw mut applied,
                    &raw mut d,
                )
            } else {
                rm_edl_settings_apply_env_text(
                    &raw mut s,
                    input.as_ptr(),
                    input.len(),
                    &raw mut applied,
                    &raw mut d,
                )
            }
        };
        let mut words = expect.split(' ');
        if words.next().unwrap() == "ok" {
            assert_eq!(r, RM_EDL_OK, "{id}");
            assert_eq!(
                applied,
                words.next().unwrap().parse::<usize>().unwrap(),
                "{id}"
            );
        } else {
            assert_eq!(r, kind_code(words.next().unwrap()), "{id}");
            assert_eq!(d.kind, r, "{id}");
            assert_eq!(
                d.line,
                words.next().unwrap().parse::<u32>().unwrap(),
                "{id}"
            );
            assert_eq!(applied, 12345, "{id}: output unchanged after an error");
        }
        for check in checks.split(';').filter(|c| !c.is_empty()) {
            let (key, vals) = check.split_once('=').unwrap();
            let (v, sd) = vals.split_once(' ').unwrap();
            let mut m = RmEdlMeasured {
                value: 0.0,
                std_dev: 0.0,
            };
            // SAFETY: all pointers are valid for the lengths given.
            let r = unsafe {
                rm_edl_settings_get(
                    &raw const s,
                    key.as_ptr(),
                    key.len(),
                    &raw mut m,
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(r, RM_EDL_OK, "{id} {key}");
            assert_eq!(m.value, v.parse::<f64>().unwrap(), "{id} {key}");
            assert_eq!(m.std_dev, sd.parse::<f64>().unwrap(), "{id} {key} sd");
        }
        cases += 1;
    }
    assert_eq!(cases, 41);
}

#[test]
fn null_pointers_give_their_status() {
    let mut s = default_settings();
    let key = "constants.parsec";
    let mut m = RmEdlMeasured {
        value: 7.0,
        std_dev: 8.0,
    };
    let mut n = 0usize;
    let mut fp = 0u64;
    let mut info = MaybeUninit::<RmEdlSettingInfo>::uninit();
    let np = core::ptr::null_mut::<Settings>();
    let nd = core::ptr::null_mut::<RmEdlDetail>();
    let mut d = detail();
    // SAFETY: the null pointers are the test; the other pointers are valid.
    unsafe {
        assert_eq!(
            rm_edl_settings_default(core::ptr::null_mut(), &raw mut d),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(d.kind, RM_EDL_NULL_POINTER);
        assert_eq!(
            rm_edl_settings_get(np, key.as_ptr(), key.len(), &raw mut m, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_get(&raw const s, core::ptr::null(), 0, &raw mut m, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_get(
                &raw const s,
                key.as_ptr(),
                key.len(),
                core::ptr::null_mut(),
                nd
            ),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            m,
            RmEdlMeasured {
                value: 7.0,
                std_dev: 8.0
            }
        );
        assert_eq!(
            rm_edl_settings_set(np, key.as_ptr(), key.len(), 1.0, 0.0, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_set(&raw mut s, core::ptr::null(), 0, 1.0, 0.0, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_set_fraction(np, key.as_ptr(), key.len(), 1, 3, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_set_named(
                &raw mut s,
                key.as_ptr(),
                key.len(),
                core::ptr::null(),
                0,
                nd
            ),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_apply_yaml(np, key.as_ptr(), key.len(), &raw mut n, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_apply_yaml(
                &raw mut s,
                key.as_ptr(),
                key.len(),
                core::ptr::null_mut(),
                nd
            ),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_apply_env_text(&raw mut s, core::ptr::null(), 0, &raw mut n, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_apply_env_var(
                &raw mut s,
                core::ptr::null(),
                0,
                key.as_ptr(),
                key.len(),
                core::ptr::null_mut(),
                nd
            ),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_yaml(np, core::ptr::null_mut(), 0, &raw mut n, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_yaml(&raw const s, core::ptr::null_mut(), 4, &raw mut n, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_yaml(
                &raw const s,
                core::ptr::null_mut(),
                0,
                core::ptr::null_mut(),
                nd
            ),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_fingerprint(np, &raw mut fp, nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(rm_edl_settings_validate(np, nd), RM_EDL_NULL_POINTER);
        assert_eq!(
            rm_edl_settings_info(0, core::ptr::null_mut(), nd),
            RM_EDL_NULL_POINTER
        );
        assert_eq!(
            rm_edl_settings_info(9999, info.as_mut_ptr(), nd),
            RM_EDL_BAD_ARGUMENT
        );
    }
    assert_eq!((n, fp), (0, 0));
    assert_eq!(s, Settings::DEFAULT);
}

#[test]
fn set_get_yaml_info_and_errors() {
    let mut s = default_settings();
    let mut d = detail();
    let key = "constants.parsec";
    // SAFETY: all pointers are valid for the lengths given.
    unsafe {
        assert_eq!(
            rm_edl_settings_set(&raw mut s, key.as_ptr(), key.len(), 3e16, 1e12, &raw mut d),
            RM_EDL_OK
        );
        assert_eq!(
            rm_edl_settings_set(&raw mut s, key.as_ptr(), key.len(), 3e16, -1.0, &raw mut d),
            RM_EDL_BAD_STD_DEV
        );
        assert_eq!(
            rm_edl_settings_set(&raw mut s, key.as_ptr(), key.len(), -3.0, 0.0, &raw mut d),
            RM_EDL_CONFIG_OUT_OF_RANGE
        );
        assert_eq!(
            rm_edl_settings_set_fraction(&raw mut s, key.as_ptr(), key.len(), 1, 0, &raw mut d),
            RM_EDL_CONFIG_BAD_NUMBER
        );
        let bad = [0xffu8, 0xfe];
        assert_eq!(
            rm_edl_settings_set(&raw mut s, bad.as_ptr(), 2, 1.0, 0.0, &raw mut d),
            RM_EDL_BAD_ARGUMENT
        );
        assert_eq!(d.kind, RM_EDL_BAD_ARGUMENT);
        let mut applied = 0;
        assert_eq!(
            rm_edl_settings_apply_env_var(
                &raw mut s,
                b"HOME".as_ptr(),
                4,
                b"x".as_ptr(),
                1,
                &raw mut applied,
                &raw mut d
            ),
            RM_EDL_OK
        );
        assert_eq!(applied, 0);
        let mut needed = 0usize;
        assert_eq!(
            rm_edl_settings_yaml(
                &raw const s,
                core::ptr::null_mut(),
                0,
                &raw mut needed,
                &raw mut d
            ),
            RM_EDL_OK
        );
        let mut buf = vec![0u8; needed];
        assert_eq!(
            rm_edl_settings_yaml(
                &raw const s,
                buf.as_mut_ptr(),
                buf.len(),
                &raw mut needed,
                &raw mut d
            ),
            RM_EDL_OK
        );
        assert_eq!(String::from_utf8(buf).unwrap(), s.yaml().to_string());
        let mut fp = 0;
        assert_eq!(
            rm_edl_settings_fingerprint(&raw const s, &raw mut fp, &raw mut d),
            RM_EDL_OK
        );
        assert_eq!(fp, s.fingerprint());
        assert_eq!(
            rm_edl_settings_validate(&raw const s, &raw mut d),
            RM_EDL_OK
        );
        let mut info = MaybeUninit::<RmEdlSettingInfo>::uninit();
        assert_eq!(
            rm_edl_settings_info(0, info.as_mut_ptr(), &raw mut d),
            RM_EDL_OK
        );
        let i = info.assume_init();
        let k = core::slice::from_raw_parts(i.key, i.key_len);
        assert_eq!(k, Settings::info()[0].key.as_bytes());
    }
    assert_eq!(rm_edl_settings_info_count(), Settings::info().len());
    assert_eq!(rm_edl_settings_size(), size_of::<Settings>());
    assert_eq!(rm_edl_settings_align(), align_of::<Settings>());
}
