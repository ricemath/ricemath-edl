//! The `_batch` exports: arrays in, an array out. Written by hand; `tools/gen_capi.py` reads it for the header.
//!
//! Each export has one pointer for each input, one length `len` for all of them, and the result buffer
//! `out` with its capacity `out_len`. `out_len` must equal `len`, else the status is
//! `RM_EDL_LENGTH_MISMATCH` and `out` is unchanged. An element with an invalid input gets NaN in `out`; the
//! status is that of the plain function for the first such element and `bad_index` (may be null) gets its
//! index. After any other error `out` is unchanged. The feature `simd` of the root crate gives the same bits.

#![expect(clippy::multiple_unsafe_ops_per_block, reason = "numeric code")]

use super::{
    Fail, RM_EDL_INTERNAL, RM_EDL_LENGTH_MISMATCH, Res, RmEdlDetail, Settings, convective_set,
    guard, null, settings_ref, slice_of,
};
use ricemath_edl::batch::BatchResult;

/// Checks the lengths and the output pointer; gives the input slice length and the output slice.
unsafe fn out_slice<'a>(out: *mut f64, out_len: usize, len: usize) -> Result<&'a mut [f64], Fail> {
    if out.is_null() || !out.is_aligned() {
        return Err(null());
    }
    if out_len != len {
        return Err(Fail {
            argument: "out_len",
            ..Fail::code(
                RM_EDL_LENGTH_MISMATCH,
                "result buffer has not the length of the inputs",
            )
        });
    }
    // SAFETY: the caller promises that `out` points to `out_len` writable doubles that no other thread uses.
    Ok(unsafe { core::slice::from_raw_parts_mut(out, out_len) })
}

/// Turns the result of a batch call into a status; writes the index of the first bad element.
unsafe fn finish(r: BatchResult, bad_index: *mut usize) -> Res {
    match r {
        Ok(None) => Ok(()),
        Ok(Some(e)) => {
            if !bad_index.is_null() && bad_index.is_aligned() {
                // SAFETY: `bad_index` is non-null and aligned; the caller promises that it is writable.
                unsafe { bad_index.write(e.index) };
            }
            Err(e.error.into())
        }
        Err(ricemath_edl::batch::BatchError::LengthMismatch { argument, .. }) => Err(Fail {
            argument,
            ..Fail::code(
                RM_EDL_LENGTH_MISMATCH,
                "slice has not the length of the result",
            )
        }),
        Err(_) => Err(Fail::code(RM_EDL_INTERNAL, "unknown error")),
    }
}

/// Ballistic entry speed in m/s at the density of each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_entry_speed_batch(
    entry_speed_m_per_s: *const f64,
    entry_angle_rad: *const f64,
    density_kg_per_m3: *const f64,
    scale_height_m: *const f64,
    ballistic_coefficient_kg_per_m2: *const f64,
    len: usize,
    out: *mut f64,
    out_len: usize,
    bad_index: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let entry_speed_m_per_s = slice_of(entry_speed_m_per_s, len)?;
            let entry_angle_rad = slice_of(entry_angle_rad, len)?;
            let density_kg_per_m3 = slice_of(density_kg_per_m3, len)?;
            let scale_height_m = slice_of(scale_height_m, len)?;
            let ballistic_coefficient_kg_per_m2 = slice_of(ballistic_coefficient_kg_per_m2, len)?;
            let o = out_slice(out, out_len, len)?;
            finish(
                ricemath_edl::batch::ballistic_entry_speed_batch(
                    entry_speed_m_per_s,
                    entry_angle_rad,
                    density_kg_per_m3,
                    scale_height_m,
                    ballistic_coefficient_kg_per_m2,
                    o,
                ),
                bad_index,
            )
        })
    }
}

/// Stagnation-point convective heat flux in W/m^2 for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_convective_heat_flux_batch(
    set_key: *const u8,
    set_key_len: usize,
    density_kg_per_m3: *const f64,
    speed_m_per_s: *const f64,
    nose_radius_m: *const f64,
    len: usize,
    out: *mut f64,
    out_len: usize,
    bad_index: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let s = convective_set(set_key, set_key_len)?;
            let density_kg_per_m3 = slice_of(density_kg_per_m3, len)?;
            let speed_m_per_s = slice_of(speed_m_per_s, len)?;
            let nose_radius_m = slice_of(nose_radius_m, len)?;
            let o = out_slice(out, out_len, len)?;
            finish(
                ricemath_edl::batch::convective_heat_flux_batch(
                    &s,
                    density_kg_per_m3,
                    speed_m_per_s,
                    nose_radius_m,
                    o,
                ),
                bad_index,
            )
        })
    }
}

/// Plasma attenuation in dB/m for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_attenuation_db_per_m_batch(
    settings: *const Settings,
    electron_density_per_m3: *const f64,
    frequency_hz: *const f64,
    collision_frequency_hz: *const f64,
    len: usize,
    out: *mut f64,
    out_len: usize,
    bad_index: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let s = settings_ref(settings)?;
            let electron_density_per_m3 = slice_of(electron_density_per_m3, len)?;
            let frequency_hz = slice_of(frequency_hz, len)?;
            let collision_frequency_hz = slice_of(collision_frequency_hz, len)?;
            let o = out_slice(out, out_len, len)?;
            finish(
                ricemath_edl::batch::plasma_attenuation_db_per_m_batch(
                    s,
                    electron_density_per_m3,
                    frequency_hz,
                    collision_frequency_hz,
                    o,
                ),
                bad_index,
            )
        })
    }
}

/// Plasma frequency in Hz for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_frequency_batch(
    settings: *const Settings,
    electron_density_per_m3: *const f64,
    len: usize,
    out: *mut f64,
    out_len: usize,
    bad_index: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let s = settings_ref(settings)?;
            let electron_density_per_m3 = slice_of(electron_density_per_m3, len)?;
            let o = out_slice(out, out_len, len)?;
            finish(
                ricemath_edl::batch::plasma_frequency_batch(s, electron_density_per_m3, o),
                bad_index,
            )
        })
    }
}

/// Steady descent rate in m/s for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_descent_rate_batch(
    mass_kg: *const f64,
    gravity_m_per_s2: *const f64,
    density_kg_per_m3: *const f64,
    drag_area_m2: *const f64,
    len: usize,
    out: *mut f64,
    out_len: usize,
    bad_index: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let mass_kg = slice_of(mass_kg, len)?;
            let gravity_m_per_s2 = slice_of(gravity_m_per_s2, len)?;
            let density_kg_per_m3 = slice_of(density_kg_per_m3, len)?;
            let drag_area_m2 = slice_of(drag_area_m2, len)?;
            let o = out_slice(out, out_len, len)?;
            finish(
                ricemath_edl::batch::descent_rate_batch(
                    mass_kg,
                    gravity_m_per_s2,
                    density_kg_per_m3,
                    drag_area_m2,
                    o,
                ),
                bad_index,
            )
        })
    }
}

/// Drag area in m^2 for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_drag_area_for_rate_batch(
    mass_kg: *const f64,
    gravity_m_per_s2: *const f64,
    density_kg_per_m3: *const f64,
    rate_m_per_s: *const f64,
    len: usize,
    out: *mut f64,
    out_len: usize,
    bad_index: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let mass_kg = slice_of(mass_kg, len)?;
            let gravity_m_per_s2 = slice_of(gravity_m_per_s2, len)?;
            let density_kg_per_m3 = slice_of(density_kg_per_m3, len)?;
            let rate_m_per_s = slice_of(rate_m_per_s, len)?;
            let o = out_slice(out, out_len, len)?;
            finish(
                ricemath_edl::batch::drag_area_for_rate_batch(
                    mass_kg,
                    gravity_m_per_s2,
                    density_kg_per_m3,
                    rate_m_per_s,
                    o,
                ),
                bad_index,
            )
        })
    }
}

/// Nominal canopy diameter in m for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_canopy_diameter_batch(
    drag_area_m2: *const f64,
    drag_coefficient: *const f64,
    len: usize,
    out: *mut f64,
    out_len: usize,
    bad_index: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let drag_area_m2 = slice_of(drag_area_m2, len)?;
            let drag_coefficient = slice_of(drag_coefficient, len)?;
            let o = out_slice(out, out_len, len)?;
            finish(
                ricemath_edl::batch::canopy_diameter_batch(drag_area_m2, drag_coefficient, o),
                bad_index,
            )
        })
    }
}

/// Filling time in s for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_filling_time_batch(
    fill_constant: *const f64,
    nominal_diameter_m: *const f64,
    speed_m_per_s: *const f64,
    len: usize,
    out: *mut f64,
    out_len: usize,
    bad_index: *mut usize,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            let fill_constant = slice_of(fill_constant, len)?;
            let nominal_diameter_m = slice_of(nominal_diameter_m, len)?;
            let speed_m_per_s = slice_of(speed_m_per_s, len)?;
            let o = out_slice(out, out_len, len)?;
            finish(
                ricemath_edl::batch::filling_time_batch(
                    fill_constant,
                    nominal_diameter_m,
                    speed_m_per_s,
                    o,
                ),
                bad_index,
            )
        })
    }
}
