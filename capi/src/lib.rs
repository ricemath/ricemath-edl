//! C interface of `ricemath-edl`: the error codes, the settings record with the config text, and the
//! functions of the module `heating`.
//!
//! Each export is named `rm_edl_<name>` and returns an `int32_t` status. The header is
//! `include/ricemath_edl.h`; `tools/gen_capi.py` writes it from this file. The functions call
//! the functions of the modules `settings` and `config` of the root crate: there is no second parser.
//! Nothing here allocates memory or keeps state. A panic never crosses the boundary: it gives
//! `RM_EDL_INTERNAL`. After an error the outputs are unchanged.
//!
//! `unsafe` is only at the C boundary, each time with a `// SAFETY:` comment.
// The exports are `unsafe extern "C"` and take raw pointers; their rules are in the header.
#![expect(
    clippy::missing_safety_doc,
    reason = "the C boundary documents safety in the header"
)]
#![expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "each export is one C call with its pointer checks"
)]
#![expect(
    clippy::similar_names,
    clippy::indexing_slicing,
    reason = "names follow the symbols of the formulas; indices are checked against the lengths first"
)]
#![expect(
    missing_docs,
    reason = "the fields of the repr(C) records are documented in the header"
)]

use core::fmt::{self, Write};
use core::panic::AssertUnwindSafe;
use ricemath_edl::heating::{self, ConvectiveSet, FAY_RIDDELL_1958, VENUS_RADIATIVE};
use ricemath_edl::{
    ConfigError, ConfigErrorKind, Error, Measured, Settings, Uncertain, UncertainError, Warning,
    WarningKind,
};
use ricemath_edl::{parachute, plasma};
use std::panic::catch_unwind;

/// Success.
pub const RM_EDL_OK: i32 = 0;
/// A pointer argument is null.
pub const RM_EDL_NULL_POINTER: i32 = 1;
/// An internal error (a panic that the boundary caught).
pub const RM_EDL_INTERNAL: i32 = 2;
/// An argument is not valid: text that is not UTF-8, a misaligned block or an index outside the list.
pub const RM_EDL_BAD_ARGUMENT: i32 = 3;
/// A batch call: the result buffer has not the length of the inputs.
pub const RM_EDL_LENGTH_MISMATCH: i32 = 4;
/// `Error::OutOfRange`.
pub const RM_EDL_OUT_OF_RANGE: i32 = 10;
/// `Error::NotFinite`.
pub const RM_EDL_NOT_FINITE: i32 = 11;
/// `Error::BadSetting`.
pub const RM_EDL_BAD_SETTING: i32 = 12;
/// `UncertainError::BadStdDev`.
pub const RM_EDL_BAD_STD_DEV: i32 = 20;
/// `UncertainError::BadCorrelation`.
pub const RM_EDL_BAD_CORRELATION: i32 = 21;
/// `UncertainError::Unavailable`.
pub const RM_EDL_UNAVAILABLE: i32 = 22;
/// `ConfigErrorKind::UnknownKey`.
pub const RM_EDL_CONFIG_UNKNOWN_KEY: i32 = 30;
/// `ConfigErrorKind::UnknownSet`.
pub const RM_EDL_CONFIG_UNKNOWN_SET: i32 = 31;
/// `ConfigErrorKind::BadNumber`.
pub const RM_EDL_CONFIG_BAD_NUMBER: i32 = 32;
/// `ConfigErrorKind::OutOfRange`.
pub const RM_EDL_CONFIG_OUT_OF_RANGE: i32 = 33;
/// `ConfigErrorKind::NegativeStdDev`.
pub const RM_EDL_CONFIG_NEGATIVE_STD_DEV: i32 = 34;
/// `ConfigErrorKind::BadSyntax`.
pub const RM_EDL_CONFIG_BAD_SYNTAX: i32 = 35;
/// `ConfigErrorKind::TooDeep`.
pub const RM_EDL_CONFIG_TOO_DEEP: i32 = 36;
/// `ConfigErrorKind::DuplicateKey`.
pub const RM_EDL_CONFIG_DUPLICATE_KEY: i32 = 37;
/// `ConfigErrorKind::DuplicateSection`.
pub const RM_EDL_CONFIG_DUPLICATE_SECTION: i32 = 38;
/// `ConfigErrorKind::NotSupported`.
pub const RM_EDL_CONFIG_NOT_SUPPORTED: i32 = 39;

/// No warning.
pub const RM_EDL_WARNING_NONE: i32 = 0;
/// `WarningKind::NearLimit`.
pub const RM_EDL_WARNING_NEAR_LIMIT: i32 = 1;
/// `WarningKind::OutsideCalibration`.
pub const RM_EDL_WARNING_OUTSIDE_CALIBRATION: i32 = 2;

/// A measured number.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmEdlMeasured {
    pub value: f64,
    pub std_dev: f64,
}

/// An uncertain result. `warning_input` is static text (not NUL-terminated) of `warning_input_len` bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmEdlUncertain {
    pub value: f64,
    pub std_dev: f64,
    pub warning_kind: i32,
    pub warning_input: *const u8,
    pub warning_input_len: usize,
}

/// A budget of an uncertain result.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmEdlBudget {
    pub value: f64,
    pub from_inputs: f64,
    pub from_settings: f64,
    pub scatter: f64,
    pub total: f64,
    pub warning_kind: i32,
    pub warning_input: *const u8,
    pub warning_input_len: usize,
}

/// The detail of an error: the status, the argument name, the reason, and for config text the
/// line (first line 1) and the byte range. The texts are static and not NUL-terminated.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmEdlDetail {
    pub kind: i32,
    pub argument: *const u8,
    pub argument_len: usize,
    pub reason: *const u8,
    pub reason_len: usize,
    pub line: u32,
    pub start: u32,
    pub end: u32,
}

/// One entry of the list of settings. The texts are static and not NUL-terminated.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmEdlSettingInfo {
    pub key: *const u8,
    pub key_len: usize,
    pub unit: *const u8,
    pub unit_len: usize,
    pub citation: *const u8,
    pub citation_len: usize,
    pub locator: *const u8,
    pub locator_len: usize,
    pub text: *const u8,
    pub text_len: usize,
    pub exact: i32,
}

fn warning_parts(w: Option<Warning>) -> (i32, *const u8, usize) {
    match w {
        None => (RM_EDL_WARNING_NONE, core::ptr::null(), 0),
        Some(w) => {
            let kind = match w.kind {
                WarningKind::OutsideCalibration => RM_EDL_WARNING_OUTSIDE_CALIBRATION,
                _ => RM_EDL_WARNING_NEAR_LIMIT,
            };
            (kind, w.input.as_ptr(), w.input.len())
        }
    }
}

impl From<Uncertain<f64>> for RmEdlUncertain {
    fn from(u: Uncertain<f64>) -> Self {
        let (warning_kind, warning_input, warning_input_len) = warning_parts(u.warning);
        Self {
            value: u.value,
            std_dev: u.std_dev,
            warning_kind,
            warning_input,
            warning_input_len,
        }
    }
}

impl From<ricemath_edl::Budget<f64>> for RmEdlBudget {
    fn from(b: ricemath_edl::Budget<f64>) -> Self {
        let (warning_kind, warning_input, warning_input_len) = warning_parts(b.warning);
        Self {
            value: b.value,
            from_inputs: b.from_inputs,
            from_settings: b.from_settings,
            scatter: b.scatter,
            total: b.total,
            warning_kind,
            warning_input,
            warning_input_len,
        }
    }
}

/// An error inside the boundary: a code and the detail.
struct Fail {
    code: i32,
    argument: &'static str,
    reason: &'static str,
    line: u32,
    start: u32,
    end: u32,
}

impl Fail {
    const fn code(code: i32, reason: &'static str) -> Self {
        Self {
            code,
            argument: "",
            reason,
            line: 0,
            start: 0,
            end: 0,
        }
    }
}

type Res = Result<(), Fail>;

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        match e {
            Error::OutOfRange { argument } => Fail {
                argument,
                ..Self::code(RM_EDL_OUT_OF_RANGE, "argument is outside its range")
            },
            Error::NotFinite { argument } => Fail {
                argument,
                ..Self::code(RM_EDL_NOT_FINITE, "result is not finite")
            },
            Error::BadSetting { setting } => Fail {
                argument: setting,
                ..Self::code(RM_EDL_BAD_SETTING, "setting is not valid")
            },
            _ => Self::code(RM_EDL_INTERNAL, "unknown error"),
        }
    }
}

impl From<UncertainError> for Fail {
    fn from(e: UncertainError) -> Self {
        match e {
            UncertainError::BadStdDev { input } => Fail {
                argument: input,
                ..Self::code(RM_EDL_BAD_STD_DEV, "std_dev is negative, infinite or NaN")
            },
            UncertainError::BadCorrelation { reason } => Self::code(RM_EDL_BAD_CORRELATION, reason),
            UncertainError::Unavailable(u) => Self::code(RM_EDL_UNAVAILABLE, u.reason),
            UncertainError::Plain(e) => e.into(),
            _ => Self::code(RM_EDL_INTERNAL, "unknown error"),
        }
    }
}

impl From<ConfigError> for Fail {
    fn from(e: ConfigError) -> Self {
        let (code, reason) = match e.kind {
            ConfigErrorKind::UnknownKey => (RM_EDL_CONFIG_UNKNOWN_KEY, "unknown key"),
            ConfigErrorKind::UnknownSet => (RM_EDL_CONFIG_UNKNOWN_SET, "unknown set name"),
            ConfigErrorKind::BadNumber => (RM_EDL_CONFIG_BAD_NUMBER, "not a finite number"),
            ConfigErrorKind::OutOfRange => {
                (RM_EDL_CONFIG_OUT_OF_RANGE, "value is outside its range")
            }
            ConfigErrorKind::NegativeStdDev => (
                RM_EDL_CONFIG_NEGATIVE_STD_DEV,
                "standard deviation is negative",
            ),
            ConfigErrorKind::BadSyntax => {
                (RM_EDL_CONFIG_BAD_SYNTAX, "text is not in the accepted form")
            }
            ConfigErrorKind::TooDeep => (RM_EDL_CONFIG_TOO_DEEP, "block is nested too deep"),
            ConfigErrorKind::DuplicateKey => (RM_EDL_CONFIG_DUPLICATE_KEY, "key occurs two times"),
            ConfigErrorKind::DuplicateSection => {
                (RM_EDL_CONFIG_DUPLICATE_SECTION, "section occurs two times")
            }
            ConfigErrorKind::NotSupported => {
                (RM_EDL_CONFIG_NOT_SUPPORTED, "YAML form is not supported")
            }
            _ => (RM_EDL_INTERNAL, "unknown error"),
        };
        Fail {
            code,
            argument: "",
            reason,
            line: e.line,
            start: e.start,
            end: e.end,
        }
    }
}

/// Runs `f`, catches a panic, and writes the detail on an error.
unsafe fn guard(detail: *mut RmEdlDetail, f: impl FnOnce() -> Res) -> i32 {
    let fail = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => return RM_EDL_OK,
        Ok(Err(fail)) => fail,
        Err(_) => Fail::code(RM_EDL_INTERNAL, "internal error"),
    };
    if !detail.is_null() {
        // SAFETY: the caller promises that a non-null `detail` points to a writable `RmEdlDetail`.
        unsafe {
            detail.write(RmEdlDetail {
                kind: fail.code,
                argument: fail.argument.as_ptr(),
                argument_len: fail.argument.len(),
                reason: fail.reason.as_ptr(),
                reason_len: fail.reason.len(),
                line: fail.line,
                start: fail.start,
                end: fail.end,
            });
        }
    }
    fail.code
}

const fn null() -> Fail {
    Fail::code(RM_EDL_NULL_POINTER, "null pointer")
}

/// Text from a pointer and a length.
unsafe fn text<'a>(p: *const u8, len: usize) -> Result<&'a str, Fail> {
    if p.is_null() {
        return Err(null());
    }
    // SAFETY: the caller promises that `p` points to `len` readable bytes.
    let bytes = unsafe { core::slice::from_raw_parts(p, len) };
    core::str::from_utf8(bytes).map_err(|_| Fail::code(RM_EDL_BAD_ARGUMENT, "text is not UTF-8"))
}

/// A shared reference to the settings block.
unsafe fn settings_ref<'a>(p: *const Settings) -> Result<&'a Settings, Fail> {
    if p.is_null() {
        return Err(null());
    }
    if !p.is_aligned() {
        return Err(Fail::code(
            RM_EDL_BAD_ARGUMENT,
            "settings block is misaligned",
        ));
    }
    // SAFETY: the caller promises that a settings block from `rm_edl_settings_default` is at `p`.
    Ok(unsafe { &*p })
}

/// An exclusive reference to the settings block.
unsafe fn settings_mut<'a>(p: *mut Settings) -> Result<&'a mut Settings, Fail> {
    if p.is_null() {
        return Err(null());
    }
    if !p.is_aligned() {
        return Err(Fail::code(
            RM_EDL_BAD_ARGUMENT,
            "settings block is misaligned",
        ));
    }
    // SAFETY: the caller promises that a settings block from `rm_edl_settings_default` is at `p`
    // and that no other thread uses it during the call.
    Ok(unsafe { &mut *p })
}

/// Writes `value` to a non-null output pointer.
unsafe fn put<T>(out: *mut T, value: T) -> Res {
    if out.is_null() || !out.is_aligned() {
        return Err(null());
    }
    // SAFETY: `out` is non-null and aligned; the caller promises that it is writable.
    unsafe { out.write(value) };
    Ok(())
}

/// Checks the output pointer before the work, so that an error leaves the outputs unchanged.
fn need<T>(out: *mut T) -> Res {
    if out.is_null() { Err(null()) } else { Ok(()) }
}

/// The size in bytes of the settings block.
#[unsafe(no_mangle)]
pub extern "C" fn rm_edl_settings_size() -> usize {
    size_of::<Settings>()
}

/// The alignment in bytes of the settings block.
#[unsafe(no_mangle)]
pub extern "C" fn rm_edl_settings_align() -> usize {
    align_of::<Settings>()
}

/// Writes the default settings to the block `out` of the caller (`rm_edl_settings_size` bytes,
/// aligned to `rm_edl_settings_align`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_default(
    out: *mut Settings,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: `guard` and `put` only write through pointers that the caller promised are valid.
    unsafe { guard(detail, || put(out, Settings::DEFAULT)) }
}

/// Reads a number by key. The key `name_sd` gives the standard deviation of `name` as `value`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_get(
    settings: *const Settings,
    key: *const u8,
    key_len: usize,
    out: *mut RmEdlMeasured,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let key = text(key, key_len)?;
            let m = s
                .get(key)
                .ok_or(Fail::code(RM_EDL_CONFIG_UNKNOWN_KEY, "unknown key"))?;
            put(
                out,
                RmEdlMeasured {
                    value: m.value(),
                    std_dev: m.std_dev(),
                },
            )
        })
    }
}

/// Sets a number by key, with its value and standard deviation. For `name_sd`, `value` is the
/// standard deviation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_set(
    settings: *mut Settings,
    key: *const u8,
    key_len: usize,
    value: f64,
    std_dev: f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let s = settings_mut(settings)?;
            let key = text(key, key_len)?;
            let m = Measured::new(value, std_dev)?;
            s.set(key, m)?;
            Ok(())
        })
    }
}

/// Sets a number by key to the fraction `num/den`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_set_fraction(
    settings: *mut Settings,
    key: *const u8,
    key_len: usize,
    num: i64,
    den: i64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let s = settings_mut(settings)?;
            let key = text(key, key_len)?;
            s.set_fraction(key, num, den)?;
            Ok(())
        })
    }
}

/// Selects a named set for a set field.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_set_named(
    settings: *mut Settings,
    key: *const u8,
    key_len: usize,
    set_key: *const u8,
    set_key_len: usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let s = settings_mut(settings)?;
            let key = text(key, key_len)?;
            let set_key = text(set_key, set_key_len)?;
            s.set_named(key, set_key)?;
            Ok(())
        })
    }
}

/// Applies the text of a `.yml` file; writes the number of lines applied to `applied`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_apply_yaml(
    settings: *mut Settings,
    text_ptr: *const u8,
    text_len: usize,
    applied: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(applied)?;
            let s = settings_mut(settings)?;
            let t = text(text_ptr, text_len)?;
            let n = s.apply_yaml(t)?;
            put(applied, n)
        })
    }
}

/// Applies the text of a `.env` file; writes the number of lines applied to `applied`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_apply_env_text(
    settings: *mut Settings,
    text_ptr: *const u8,
    text_len: usize,
    applied: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(applied)?;
            let s = settings_mut(settings)?;
            let t = text(text_ptr, text_len)?;
            let n = s.apply_env_text(t)?;
            put(applied, n)
        })
    }
}

/// Applies one environment variable; `applied` is 1, or 0 when the name is not for this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_apply_env_var(
    settings: *mut Settings,
    name: *const u8,
    name_len: usize,
    value: *const u8,
    value_len: usize,
    applied: *mut i32,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(applied)?;
            let s = settings_mut(settings)?;
            let name = text(name, name_len)?;
            let value = text(value, value_len)?;
            let done = s.apply_env_var(name, value)?;
            put(applied, i32::from(done))
        })
    }
}

/// Writes bytes into a caller buffer and counts all bytes, also those that do not fit.
struct BufWriter {
    buf: *mut u8,
    cap: usize,
    len: usize,
}

impl Write for BufWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let room = self.cap.saturating_sub(self.len).min(s.len());
        if room > 0 {
            // SAFETY: `buf` has `cap` writable bytes and `len + room <= cap`.
            unsafe { core::ptr::copy_nonoverlapping(s.as_ptr(), self.buf.add(self.len), room) };
        }
        self.len += s.len();
        Ok(())
    }
}

/// Writes the settings as config text to `buf` (`cap` bytes, no terminating NUL) and the needed
/// size in bytes to `needed`. When `needed` is more than `cap`, the text is cut and not complete.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_yaml(
    settings: *const Settings,
    buf: *mut u8,
    cap: usize,
    needed: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(needed)?;
            let s = settings_ref(settings)?;
            if buf.is_null() && cap > 0 {
                return Err(null());
            }
            let mut w = BufWriter { buf, cap, len: 0 };
            write!(w, "{}", s.yaml()).map_err(|_| Fail::code(RM_EDL_INTERNAL, "write failed"))?;
            put(needed, w.len)
        })
    }
}

/// The fingerprint (FNV-1a, 64 bit) of the config text of the settings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_fingerprint(
    settings: *const Settings,
    out: *mut u64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            put(out, s.fingerprint())
        })
    }
}

/// Checks that each value is finite and in its range.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_validate(
    settings: *const Settings,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            settings_ref(settings)?.validate()?;
            Ok(())
        })
    }
}

/// The number of entries of the list of settings.
#[unsafe(no_mangle)]
pub extern "C" fn rm_edl_settings_info_count() -> usize {
    Settings::info().len()
}

/// The entry `index` of the list of settings: key, unit, citation, locator and text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_settings_info(
    index: usize,
    out: *mut RmEdlSettingInfo,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: `guard` and `put` only write through pointers that the caller promised are valid.
    unsafe {
        guard(detail, || {
            need(out)?;
            let i = Settings::info()
                .get(index)
                .ok_or(Fail::code(RM_EDL_BAD_ARGUMENT, "index is outside the list"))?;
            put(
                out,
                RmEdlSettingInfo {
                    key: i.key.as_ptr(),
                    key_len: i.key.len(),
                    unit: i.unit.as_ptr(),
                    unit_len: i.unit.len(),
                    citation: i.citation.as_ptr(),
                    citation_len: i.citation.len(),
                    locator: i.locator.as_ptr(),
                    locator_len: i.locator.len(),
                    text: i.text.as_ptr(),
                    text_len: i.text.len(),
                    exact: i32::from(i.exact),
                },
            )
        })
    }
}

// ---------------------------------------------------------------------------------------------
// Module `heating`. Calibration sets go in by key; a wrong key gives `RM_EDL_CONFIG_UNKNOWN_SET`.
// ---------------------------------------------------------------------------------------------

const fn unknown_set() -> Fail {
    Fail::code(RM_EDL_CONFIG_UNKNOWN_SET, "unknown set name")
}

/// The convective set with the key `(p, len)`.
unsafe fn convective_set(p: *const u8, len: usize) -> Result<ConvectiveSet, Fail> {
    // SAFETY: the caller of the export promises that `p` points to `len` readable bytes.
    let key = unsafe { text(p, len)? };
    ConvectiveSet::by_key(key).ok_or(unknown_set())
}

/// Checks that the key `(p, len)` is the key `want` of the only shipped set.
unsafe fn only_set(p: *const u8, len: usize, want: &str) -> Res {
    // SAFETY: the caller of the export promises that `p` points to `len` readable bytes.
    let key = unsafe { text(p, len)? };
    if key == want {
        Ok(())
    } else {
        Err(unknown_set())
    }
}

/// Stagnation-point convective heat flux in W/m^2, `k sqrt(rho/R_n) V^3`. `set_key` is a key such
/// as `sutton_graves_mars` or `tr_r376_air`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_convective_heat_flux(
    density_kg_per_m3: f64,
    speed_m_per_s: f64,
    nose_radius_m: f64,
    set_key: *const u8,
    set_key_len: usize,
    out_w_per_m2: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_w_per_m2)?;
            let set = convective_set(set_key, set_key_len)?;
            let q = heating::convective_heat_flux(
                density_kg_per_m3,
                speed_m_per_s,
                nose_radius_m,
                &set,
            )?;
            put(out_w_per_m2, q)
        })
    }
}

/// Convective heat flux in W/m^2 of the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_convective_heat_flux_enthalpy(
    stagnation_pressure_pa: f64,
    nose_radius_m: f64,
    stagnation_enthalpy_j_per_kg: f64,
    wall_enthalpy_j_per_kg: f64,
    set_key: *const u8,
    set_key_len: usize,
    out_w_per_m2: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_w_per_m2)?;
            let set = convective_set(set_key, set_key_len)?;
            let q = heating::convective_heat_flux_enthalpy(
                stagnation_pressure_pa,
                nose_radius_m,
                stagnation_enthalpy_j_per_kg,
                wall_enthalpy_j_per_kg,
                &set,
            )?;
            put(out_w_per_m2, q)
        })
    }
}

/// The coefficient `K` of a gas mixture: `count` base gases, each with a set key (pointer in
/// `keys`, length in `key_lens`) and a mass fraction in `mass_fractions`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_mixture_coefficient(
    keys: *const *const u8,
    key_lens: *const usize,
    mass_fractions: *const f64,
    count: usize,
    out: *mut RmEdlMeasured,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            if count > 0 && (keys.is_null() || key_lens.is_null() || mass_fractions.is_null()) {
                return Err(null());
            }
            let mut parts = Vec::with_capacity(count);
            for i in 0..count {
                let set = convective_set(*keys.add(i), *key_lens.add(i))?;
                parts.push((set, *mass_fractions.add(i)));
            }
            let m = heating::mixture_coefficient(&parts)?;
            put(
                out,
                RmEdlMeasured {
                    value: m.value(),
                    std_dev: m.std_dev(),
                },
            )
        })
    }
}

/// Newtonian velocity gradient at the stagnation point in 1/s.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_newtonian_velocity_gradient(
    nose_radius_m: f64,
    edge_pressure_pa: f64,
    free_stream_pressure_pa: f64,
    edge_density_kg_per_m3: f64,
    out_per_s: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_per_s)?;
            let g = heating::newtonian_velocity_gradient(
                nose_radius_m,
                edge_pressure_pa,
                free_stream_pressure_pa,
                edge_density_kg_per_m3,
            )?;
            put(out_per_s, g)
        })
    }
}

/// Fay and Riddell heat flux in W/m^2 with the set `fay_riddell_1958`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_fay_riddell_heat_flux(
    rho_e_kg_per_m3: f64,
    mu_e_pa_s: f64,
    rho_w_kg_per_m3: f64,
    mu_w_pa_s: f64,
    h_e_j_per_kg: f64,
    h_w_j_per_kg: f64,
    h_dissociation_j_per_kg: f64,
    prandtl: f64,
    lewis: f64,
    velocity_gradient_per_s: f64,
    out_w_per_m2: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_w_per_m2)?;
            let q = heating::fay_riddell_heat_flux(
                rho_e_kg_per_m3,
                mu_e_pa_s,
                rho_w_kg_per_m3,
                mu_w_pa_s,
                h_e_j_per_kg,
                h_w_j_per_kg,
                h_dissociation_j_per_kg,
                prandtl,
                lewis,
                velocity_gradient_per_s,
            )?;
            put(out_w_per_m2, q)
        })
    }
}

/// As `rm_edl_heating_fay_riddell_heat_flux`, with the set by key (the only key is `fay_riddell_1958`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_fay_riddell_heat_flux_with(
    set_key: *const u8,
    set_key_len: usize,
    rho_e_kg_per_m3: f64,
    mu_e_pa_s: f64,
    rho_w_kg_per_m3: f64,
    mu_w_pa_s: f64,
    h_e_j_per_kg: f64,
    h_w_j_per_kg: f64,
    h_dissociation_j_per_kg: f64,
    prandtl: f64,
    lewis: f64,
    velocity_gradient_per_s: f64,
    out_w_per_m2: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_w_per_m2)?;
            only_set(set_key, set_key_len, FAY_RIDDELL_1958.key)?;
            let q = heating::fay_riddell_heat_flux_with(
                &FAY_RIDDELL_1958,
                rho_e_kg_per_m3,
                mu_e_pa_s,
                rho_w_kg_per_m3,
                mu_w_pa_s,
                h_e_j_per_kg,
                h_w_j_per_kg,
                h_dissociation_j_per_kg,
                prandtl,
                lewis,
                velocity_gradient_per_s,
            )?;
            put(out_w_per_m2, q)
        })
    }
}

/// Radiative heat flux for Venus entry in W/m^2 (speed up to 12000 m/s, nose radius 0.20 to 0.75 m).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_radiative_heat_flux_venus(
    density_kg_per_m3: f64,
    speed_m_per_s: f64,
    nose_radius_m: f64,
    out_w_per_m2: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_w_per_m2)?;
            let q = heating::radiative_heat_flux_venus(
                density_kg_per_m3,
                speed_m_per_s,
                nose_radius_m,
            )?;
            put(out_w_per_m2, q)
        })
    }
}

/// As `rm_edl_heating_radiative_heat_flux_venus`, with the set by key (the only key is the key of the shipped Venus set).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_radiative_heat_flux_venus_with(
    set_key: *const u8,
    set_key_len: usize,
    density_kg_per_m3: f64,
    speed_m_per_s: f64,
    nose_radius_m: f64,
    out_w_per_m2: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_w_per_m2)?;
            only_set(set_key, set_key_len, VENUS_RADIATIVE.key)?;
            let q = heating::radiative_heat_flux_venus_with(
                &VENUS_RADIATIVE,
                density_kg_per_m3,
                speed_m_per_s,
                nose_radius_m,
            )?;
            put(out_w_per_m2, q)
        })
    }
}

/// Radiative equilibrium wall temperature in K with the default settings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_radiative_equilibrium_temperature(
    heat_flux_w_per_m2: f64,
    emissivity: f64,
    out_k: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_k)?;
            let t = heating::radiative_equilibrium_temperature(heat_flux_w_per_m2, emissivity)?;
            put(out_k, t)
        })
    }
}

/// As `rm_edl_heating_radiative_equilibrium_temperature`, with the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_radiative_equilibrium_temperature_with(
    settings: *const Settings,
    heat_flux_w_per_m2: f64,
    emissivity: f64,
    out_k: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_k)?;
            let s = settings_ref(settings)?;
            let t =
                heating::radiative_equilibrium_temperature_with(s, heat_flux_w_per_m2, emissivity)?;
            put(out_k, t)
        })
    }
}

/// Ablated mass per area in kg/m^2, `Q/q*`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_ablated_mass_per_area(
    heat_load_j_per_m2: f64,
    effective_heat_of_ablation_j_per_kg: f64,
    out_kg_per_m2: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_kg_per_m2)?;
            let m = heating::ablated_mass_per_area(
                heat_load_j_per_m2,
                effective_heat_of_ablation_j_per_kg,
            )?;
            put(out_kg_per_m2, m)
        })
    }
}

/// Recession depth in m, `Q/(q* rho)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_recession_depth(
    heat_load_j_per_m2: f64,
    effective_heat_of_ablation_j_per_kg: f64,
    density_kg_per_m3: f64,
    out_m: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_m)?;
            let d = heating::recession_depth(
                heat_load_j_per_m2,
                effective_heat_of_ablation_j_per_kg,
                density_kg_per_m3,
            )?;
            put(out_m, d)
        })
    }
}

/// Shock standoff ratio `a exp(b/M^2)` for a Mach number above 1; `a` and `b` have no default.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_shock_standoff_ratio(
    mach: f64,
    a: f64,
    b: f64,
    out_ratio: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_ratio)?;
            let r = heating::shock_standoff_ratio(mach, a, b)?;
            put(out_ratio, r)
        })
    }
}
/// A slice from a pointer and a length.
unsafe fn slice_of<'a>(p: *const f64, len: usize) -> Result<&'a [f64], Fail> {
    if p.is_null() || !p.is_aligned() {
        return Err(null());
    }
    // SAFETY: the caller promises that `p` points to `len` readable doubles.
    Ok(unsafe { core::slice::from_raw_parts(p, len) })
}

// ---------------------------------------------------------------------------------------------
// Helpers of the uncertain forms (`_u` and `_propagate`); the exports are in `forms.rs`.
// ---------------------------------------------------------------------------------------------

pub mod batch;
pub mod forms;

/// `n` measured numbers from a pointer; a bad standard deviation gives `RM_EDL_BAD_STD_DEV`.
unsafe fn measured_in<const N: usize>(p: *const RmEdlMeasured) -> Result<[Measured<f64>; N], Fail> {
    if p.is_null() || !p.is_aligned() {
        return Err(null());
    }
    // SAFETY: the caller promises that `p` points to `N` readable `RmEdlMeasured`.
    let s = unsafe { core::slice::from_raw_parts(p, N) };
    let mut out = [Measured::exact(0.0); N];
    for (o, m) in out.iter_mut().zip(s) {
        *o = Measured::new(m.value, m.std_dev)?;
    }
    Ok(out)
}

/// `N` doubles from a pointer.
unsafe fn array_in<const N: usize>(p: *const f64) -> Result<[f64; N], Fail> {
    // SAFETY: the caller promises that `p` points to `N` readable doubles.
    let s = unsafe { slice_of(p, N)? };
    Ok(core::array::from_fn(|i| s[i]))
}

/// An optional `N` by `N` matrix, row by row; null gives `None`.
unsafe fn corr_in<const N: usize>(p: *const f64) -> Result<Option<[[f64; N]; N]>, Fail> {
    if p.is_null() {
        return Ok(None);
    }
    // SAFETY: the caller promises that a non-null `p` points to `N * N` readable doubles.
    let s = unsafe { slice_of(p, N * N)? };
    Ok(Some(core::array::from_fn(|i| {
        core::array::from_fn(|j| s[i * N + j])
    })))
}

/// Writes a gradient of `N` doubles to a non-null pointer.
unsafe fn grad_out<const N: usize>(p: *mut f64, g: &[f64; N]) -> Res {
    if p.is_null() || !p.is_aligned() {
        return Err(null());
    }
    // SAFETY: `p` is non-null and aligned; the caller promises room for `N` doubles.
    unsafe { core::ptr::copy_nonoverlapping(g.as_ptr(), p, N) };
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Module `plasma`. No calibration set: the `_with` calls take the settings block.
// ---------------------------------------------------------------------------------------------

/// Saha ionization fraction in (0, 1) of one kind of atom.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_ionization_fraction(
    temperature_k: f64,
    pressure_pa: f64,
    ionization_energy_ev: f64,
    partition_ratio: f64,
    out_fraction: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_fraction)?;
            let v = plasma::ionization_fraction(
                temperature_k,
                pressure_pa,
                ionization_energy_ev,
                partition_ratio,
            )?;
            put(out_fraction, v)
        })
    }
}

/// Saha ionization fraction in (0, 1) of one kind of atom. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_ionization_fraction_with(
    settings: *const Settings,
    temperature_k: f64,
    pressure_pa: f64,
    ionization_energy_ev: f64,
    partition_ratio: f64,
    out_fraction: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_fraction)?;
            let s = settings_ref(settings)?;
            let v = plasma::ionization_fraction_with(
                s,
                temperature_k,
                pressure_pa,
                ionization_energy_ev,
                partition_ratio,
            )?;
            put(out_fraction, v)
        })
    }
}

/// Electron density in 1/m^3 from the Saha equation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_electron_density(
    temperature_k: f64,
    pressure_pa: f64,
    ionization_energy_ev: f64,
    partition_ratio: f64,
    out_per_m3: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_per_m3)?;
            let v = plasma::electron_density(
                temperature_k,
                pressure_pa,
                ionization_energy_ev,
                partition_ratio,
            )?;
            put(out_per_m3, v)
        })
    }
}

/// Electron density in 1/m^3 from the Saha equation. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_electron_density_with(
    settings: *const Settings,
    temperature_k: f64,
    pressure_pa: f64,
    ionization_energy_ev: f64,
    partition_ratio: f64,
    out_per_m3: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_per_m3)?;
            let s = settings_ref(settings)?;
            let v = plasma::electron_density_with(
                s,
                temperature_k,
                pressure_pa,
                ionization_energy_ev,
                partition_ratio,
            )?;
            put(out_per_m3, v)
        })
    }
}

/// Plasma frequency in Hz.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_frequency(
    electron_density_per_m3: f64,
    out_hz: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_hz)?;
            let v = plasma::plasma_frequency(electron_density_per_m3)?;
            put(out_hz, v)
        })
    }
}

/// Plasma frequency in Hz. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_frequency_with(
    settings: *const Settings,
    electron_density_per_m3: f64,
    out_hz: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_hz)?;
            let s = settings_ref(settings)?;
            let v = plasma::plasma_frequency_with(s, electron_density_per_m3)?;
            put(out_hz, v)
        })
    }
}

/// Electron density in 1/m^3 at which the plasma frequency equals `frequency_hz`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_critical_electron_density(
    frequency_hz: f64,
    out_per_m3: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_per_m3)?;
            let v = plasma::critical_electron_density(frequency_hz)?;
            put(out_per_m3, v)
        })
    }
}

/// Electron density in 1/m^3 at which the plasma frequency equals `frequency_hz`. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_critical_electron_density_with(
    settings: *const Settings,
    frequency_hz: f64,
    out_per_m3: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_per_m3)?;
            let s = settings_ref(settings)?;
            let v = plasma::critical_electron_density_with(s, frequency_hz)?;
            put(out_per_m3, v)
        })
    }
}

/// Debye length in m.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_debye_length(
    temperature_k: f64,
    electron_density_per_m3: f64,
    out_m: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_m)?;
            let v = plasma::debye_length(temperature_k, electron_density_per_m3)?;
            put(out_m, v)
        })
    }
}

/// Debye length in m. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_debye_length_with(
    settings: *const Settings,
    temperature_k: f64,
    electron_density_per_m3: f64,
    out_m: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_m)?;
            let s = settings_ref(settings)?;
            let v = plasma::debye_length_with(s, temperature_k, electron_density_per_m3)?;
            put(out_m, v)
        })
    }
}

/// Attenuation of a wave in a plasma in dB/m.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_attenuation_db_per_m(
    electron_density_per_m3: f64,
    frequency_hz: f64,
    collision_frequency_per_s: f64,
    out_db_per_m: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_db_per_m)?;
            let v = plasma::plasma_attenuation_db_per_m(
                electron_density_per_m3,
                frequency_hz,
                collision_frequency_per_s,
            )?;
            put(out_db_per_m, v)
        })
    }
}

/// Attenuation of a wave in a plasma in dB/m. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_attenuation_db_per_m_with(
    settings: *const Settings,
    electron_density_per_m3: f64,
    frequency_hz: f64,
    collision_frequency_per_s: f64,
    out_db_per_m: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_db_per_m)?;
            let s = settings_ref(settings)?;
            let v = plasma::plasma_attenuation_db_per_m_with(
                s,
                electron_density_per_m3,
                frequency_hz,
                collision_frequency_per_s,
            )?;
            put(out_db_per_m, v)
        })
    }
}

/// Attenuation in dB of a layer of constant density.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_layer_attenuation_db(
    electron_density_per_m3: f64,
    frequency_hz: f64,
    collision_frequency_per_s: f64,
    thickness_m: f64,
    out_db: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_db)?;
            let v = plasma::layer_attenuation_db(
                electron_density_per_m3,
                frequency_hz,
                collision_frequency_per_s,
                thickness_m,
            )?;
            put(out_db, v)
        })
    }
}

/// Attenuation in dB of a layer of constant density. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_layer_attenuation_db_with(
    settings: *const Settings,
    electron_density_per_m3: f64,
    frequency_hz: f64,
    collision_frequency_per_s: f64,
    thickness_m: f64,
    out_db: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_db)?;
            let s = settings_ref(settings)?;
            let v = plasma::layer_attenuation_db_with(
                s,
                electron_density_per_m3,
                frequency_hz,
                collision_frequency_per_s,
                thickness_m,
            )?;
            put(out_db, v)
        })
    }
}

/// Refractive index of a cold plasma: real part to `out_re`, imaginary part (at most 0) to `out_im`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_refractive_index(
    electron_density_per_m3: f64,
    frequency_hz: f64,
    collision_frequency_per_s: f64,
    out_re: *mut f64,
    out_im: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_re)?;
            need(out_im)?;
            let (re, im) = plasma::plasma_refractive_index(
                electron_density_per_m3,
                frequency_hz,
                collision_frequency_per_s,
            )?;
            put(out_re, re)?;
            put(out_im, im)
        })
    }
}

/// Refractive index of a cold plasma: real part to `out_re`, imaginary part (at most 0) to `out_im`. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_refractive_index_with(
    settings: *const Settings,
    electron_density_per_m3: f64,
    frequency_hz: f64,
    collision_frequency_per_s: f64,
    out_re: *mut f64,
    out_im: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_re)?;
            need(out_im)?;
            let s = settings_ref(settings)?;
            let (re, im) = plasma::plasma_refractive_index_with(
                s,
                electron_density_per_m3,
                frequency_hz,
                collision_frequency_per_s,
            )?;
            put(out_re, re)?;
            put(out_im, im)
        })
    }
}

/// Writes 1 to `out_flag` when the frequency is below the plasma frequency (blackout), else 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_is_blacked_out(
    electron_density_per_m3: f64,
    frequency_hz: f64,
    out_flag: *mut i32,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_flag)?;
            let b = plasma::is_blacked_out(electron_density_per_m3, frequency_hz)?;
            put(out_flag, i32::from(b))
        })
    }
}

/// Writes 1 to `out_flag` when the frequency is below the plasma frequency (blackout), else 0. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_is_blacked_out_with(
    settings: *const Settings,
    electron_density_per_m3: f64,
    frequency_hz: f64,
    out_flag: *mut i32,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_flag)?;
            let s = settings_ref(settings)?;
            let b = plasma::is_blacked_out_with(s, electron_density_per_m3, frequency_hz)?;
            put(out_flag, i32::from(b))
        })
    }
}

// ---------------------------------------------------------------------------------------------
// Module `parachute`.
// ---------------------------------------------------------------------------------------------

/// Limits of the caller for the deployment: a Mach range and a dynamic pressure range in Pa.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmEdlDeploymentLimits {
    /// Lowest Mach number.
    pub mach_min: f64,
    /// Highest Mach number.
    pub mach_max: f64,
    /// Lowest dynamic pressure in Pa.
    pub dynamic_pressure_min_pa: f64,
    /// Highest dynamic pressure in Pa.
    pub dynamic_pressure_max_pa: f64,
}

/// The answer of `rm_edl_parachute_within_deployment_limits`: 1 when that limit is passed, else 0.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmEdlLimitCheck {
    /// The Mach number is not below the lowest.
    pub mach_min: i32,
    /// The Mach number is not above the highest.
    pub mach_max: i32,
    /// The dynamic pressure is not below the lowest.
    pub dynamic_pressure_min: i32,
    /// The dynamic pressure is not above the highest.
    pub dynamic_pressure_max: i32,
    /// 1 when all four limits are passed.
    pub all: i32,
}

/// The drift over layers: east and north in m, the descent time in s.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmEdlWindDrift {
    /// Drift to the east in m.
    pub east_m: f64,
    /// Drift to the north in m.
    pub north_m: f64,
    /// Descent time in s.
    pub time_s: f64,
}

/// The landing ellipse: half axes in m, angle in rad and the share inside.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmEdlLandingEllipse {
    /// Major half axis in m.
    pub major_m: f64,
    /// Minor half axis in m.
    pub minor_m: f64,
    /// Angle of the major axis from east toward north in rad.
    pub angle_rad: f64,
    /// Share of a normal distribution inside the ellipse.
    pub share_inside: f64,
}

/// Steady descent rate in m/s.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_descent_rate(
    mass_kg: f64,
    gravity_m_per_s2: f64,
    density_kg_per_m3: f64,
    drag_area_m2: f64,
    out_m_per_s: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_m_per_s)?;
            let v = parachute::descent_rate(
                mass_kg,
                gravity_m_per_s2,
                density_kg_per_m3,
                drag_area_m2,
            )?;
            put(out_m_per_s, v)
        })
    }
}

/// Drag area in m^2 for a steady descent rate.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_drag_area_for_rate(
    mass_kg: f64,
    gravity_m_per_s2: f64,
    density_kg_per_m3: f64,
    rate_m_per_s: f64,
    out_m2: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_m2)?;
            let v = parachute::drag_area_for_rate(
                mass_kg,
                gravity_m_per_s2,
                density_kg_per_m3,
                rate_m_per_s,
            )?;
            put(out_m2, v)
        })
    }
}

/// Nominal canopy diameter in m.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_canopy_diameter(
    drag_area_m2: f64,
    drag_coefficient: f64,
    out_m: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_m)?;
            let v = parachute::canopy_diameter(drag_area_m2, drag_coefficient)?;
            put(out_m, v)
        })
    }
}

/// Filling time in s.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_filling_time(
    fill_constant: f64,
    nominal_diameter_m: f64,
    speed_m_per_s: f64,
    out_s: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_s)?;
            let v = parachute::filling_time(fill_constant, nominal_diameter_m, speed_m_per_s)?;
            put(out_s, v)
        })
    }
}

/// Opening load in N.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_opening_load(
    dynamic_pressure_pa: f64,
    drag_area_m2: f64,
    opening_load_factor: f64,
    load_reduction_factor: f64,
    out_n: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_n)?;
            let v = parachute::opening_load(
                dynamic_pressure_pa,
                drag_area_m2,
                opening_load_factor,
                load_reduction_factor,
            )?;
            put(out_n, v)
        })
    }
}

/// Opening load as a multiple of standard gravity.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_opening_load_g(
    dynamic_pressure_pa: f64,
    drag_area_m2: f64,
    opening_load_factor: f64,
    load_reduction_factor: f64,
    mass_kg: f64,
    out_g: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_g)?;
            let v = parachute::opening_load_g(
                dynamic_pressure_pa,
                drag_area_m2,
                opening_load_factor,
                load_reduction_factor,
                mass_kg,
            )?;
            put(out_g, v)
        })
    }
}

/// Opening load as a multiple of standard gravity. With the settings block of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_opening_load_g_with(
    settings: *const Settings,
    dynamic_pressure_pa: f64,
    drag_area_m2: f64,
    opening_load_factor: f64,
    load_reduction_factor: f64,
    mass_kg: f64,
    out_g: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out_g)?;
            let s = settings_ref(settings)?;
            let v = parachute::opening_load_g_with(
                s,
                dynamic_pressure_pa,
                drag_area_m2,
                opening_load_factor,
                load_reduction_factor,
                mass_kg,
            )?;
            put(out_g, v)
        })
    }
}

/// Checks a Mach number and a dynamic pressure against the limits of the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_within_deployment_limits(
    mach: f64,
    dynamic_pressure_pa: f64,
    limits: *const RmEdlDeploymentLimits,
    out: *mut RmEdlLimitCheck,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            if limits.is_null() || !limits.is_aligned() {
                return Err(null());
            }
            // SAFETY: `limits` is non-null and aligned; the caller promises that it is readable.
            let l = limits.read();
            let lim = parachute::DeploymentLimits {
                mach_min: l.mach_min,
                mach_max: l.mach_max,
                dynamic_pressure_min: l.dynamic_pressure_min_pa,
                dynamic_pressure_max: l.dynamic_pressure_max_pa,
            };
            let c = parachute::within_deployment_limits(mach, dynamic_pressure_pa, &lim)?;
            put(
                out,
                RmEdlLimitCheck {
                    mach_min: i32::from(c.mach_min),
                    mach_max: i32::from(c.mach_max),
                    dynamic_pressure_min: i32::from(c.dynamic_pressure_min),
                    dynamic_pressure_max: i32::from(c.dynamic_pressure_max),
                    all: i32::from(c.all()),
                },
            )
        })
    }
}

/// Drift over `count` layers: heights in m, descent rates in m/s, wind east and north in m/s (four arrays of `count` doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_wind_drift(
    layer_heights_m: *const f64,
    descent_rates_m_per_s: *const f64,
    wind_east_m_per_s: *const f64,
    wind_north_m_per_s: *const f64,
    count: usize,
    out: *mut RmEdlWindDrift,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let h = slice_of(layer_heights_m, count)?;
            let v = slice_of(descent_rates_m_per_s, count)?;
            let e = slice_of(wind_east_m_per_s, count)?;
            let n = slice_of(wind_north_m_per_s, count)?;
            let d = parachute::wind_drift(h, v, e, n)?;
            put(
                out,
                RmEdlWindDrift {
                    east_m: d.east,
                    north_m: d.north,
                    time_s: d.time,
                },
            )
        })
    }
}

/// Ellipse of `k` standard deviations of a 2 by 2 covariance in m^2: `covariance_m2` has 4 doubles, row by row.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_landing_ellipse(
    covariance_m2: *const f64,
    k: f64,
    out: *mut RmEdlLandingEllipse,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let c = slice_of(covariance_m2, 4)?;
            let e = parachute::landing_ellipse(&[[c[0], c[1]], [c[2], c[3]]], k)?;
            put(
                out,
                RmEdlLandingEllipse {
                    major_m: e.major,
                    minor_m: e.minor,
                    angle_rad: e.angle,
                    share_inside: e.share_inside,
                },
            )
        })
    }
}
