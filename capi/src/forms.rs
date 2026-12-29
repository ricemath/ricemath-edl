//! Written by `tools/gen_capi.py` from its table; do not edit.
//! The `_u` and `_propagate` exports of the uncertain forms.

#![expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "each export is one C call with its pointer checks"
)]

use super::{
    FAY_RIDDELL_1958, RmEdlDetail, RmEdlMeasured, RmEdlUncertain, Settings, VENUS_RADIATIVE,
    array_in, convective_set, corr_in, grad_out, guard, heating, measured_in, need, only_set,
    parachute, plasma, put, settings_ref,
};
use ricemath_edl::entry;

/// The exports of this file: `module.function`, one for each row of the table.
pub const FORMS: &[&str] = &[
    "entry.ballistic_coefficient",
    "entry.ballistic_entry_speed",
    "entry.ballistic_peak_deceleration",
    "entry.ballistic_peak_deceleration_g",
    "entry.ballistic_peak_density",
    "entry.ballistic_peak_speed",
    "entry.glide_speed",
    "entry.glide_range",
    "heating.convective_heat_flux",
    "heating.convective_heat_flux_enthalpy",
    "heating.fay_riddell_heat_flux",
    "heating.radiative_equilibrium_temperature",
    "heating.newtonian_velocity_gradient",
    "heating.radiative_heat_flux_venus",
    "heating.ablated_mass_per_area",
    "heating.recession_depth",
    "heating.shock_standoff_ratio",
    "parachute.descent_rate",
    "parachute.drag_area_for_rate",
    "parachute.canopy_diameter",
    "parachute.filling_time",
    "parachute.opening_load",
    "parachute.opening_load_g",
    "plasma.ionization_fraction",
    "plasma.electron_density",
    "plasma.plasma_frequency",
    "plasma.critical_electron_density",
    "plasma.debye_length",
    "plasma.plasma_attenuation_db_per_m",
    "plasma.layer_attenuation_db",
    "plasma.plasma_refractive_index",
];

/// `entry::ballistic_coefficient_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_coefficient_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<3>(inputs)?;
            let r = entry::ballistic_coefficient_u(m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `entry::ballistic_coefficient_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_coefficient_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = entry::ballistic_coefficient_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `entry::ballistic_entry_speed_u`: `inputs` has 5 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_entry_speed_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<5>(inputs)?;
            let r = entry::ballistic_entry_speed_u(m[0], m[1], m[2], m[3], m[4])?;
            put(out, r.into())
        })
    }
}

/// `entry::ballistic_entry_speed_propagate`: `values` and `std_devs` have 5 doubles; `correlation` has 25 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (5 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_entry_speed_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<5>(values)?;
            let d = array_in::<5>(std_devs)?;
            let c = corr_in::<5>(correlation)?;
            let r = entry::ballistic_entry_speed_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `entry::ballistic_peak_deceleration_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_peak_deceleration_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<3>(inputs)?;
            let r = entry::ballistic_peak_deceleration_u(m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `entry::ballistic_peak_deceleration_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_peak_deceleration_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = entry::ballistic_peak_deceleration_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `entry::ballistic_peak_deceleration_g_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_peak_deceleration_g_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<3>(inputs)?;
            let r = entry::ballistic_peak_deceleration_g_u(s, m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `entry::ballistic_peak_deceleration_g_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_peak_deceleration_g_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = entry::ballistic_peak_deceleration_g_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `entry::ballistic_peak_density_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_peak_density_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<3>(inputs)?;
            let r = entry::ballistic_peak_density_u(m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `entry::ballistic_peak_density_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_peak_density_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = entry::ballistic_peak_density_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `entry::ballistic_peak_speed_u`: `inputs` has 1 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_peak_speed_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<1>(inputs)?;
            let r = entry::ballistic_peak_speed_u(m[0])?;
            put(out, r.into())
        })
    }
}

/// `entry::ballistic_peak_speed_propagate`: `values` and `std_devs` have 1 doubles; `correlation` has 1 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (1 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_ballistic_peak_speed_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<1>(values)?;
            let d = array_in::<1>(std_devs)?;
            let c = corr_in::<1>(correlation)?;
            let r = entry::ballistic_peak_speed_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `entry::glide_speed_u`: `inputs` has 6 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_glide_speed_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<6>(inputs)?;
            let r = entry::glide_speed_u(m[0], m[1], m[2], m[3], m[4], m[5])?;
            put(out, r.into())
        })
    }
}

/// `entry::glide_speed_propagate`: `values` and `std_devs` have 6 doubles; `correlation` has 36 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (6 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_glide_speed_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<6>(values)?;
            let d = array_in::<6>(std_devs)?;
            let c = corr_in::<6>(correlation)?;
            let r = entry::glide_speed_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `entry::glide_range_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_glide_range_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<4>(inputs)?;
            let r = entry::glide_range_u(m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `entry::glide_range_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_entry_glide_range_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = entry::glide_range_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::convective_heat_flux_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_convective_heat_flux_u(
    set_key: *const u8,
    set_key_len: usize,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = convective_set(set_key, set_key_len)?;
            let m = measured_in::<3>(inputs)?;
            let r = heating::convective_heat_flux_u(&s, m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `heating::convective_heat_flux_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_convective_heat_flux_propagate(
    set_key: *const u8,
    set_key_len: usize,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = convective_set(set_key, set_key_len)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = heating::convective_heat_flux_propagate(&s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::convective_heat_flux_enthalpy_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_convective_heat_flux_enthalpy_u(
    set_key: *const u8,
    set_key_len: usize,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = convective_set(set_key, set_key_len)?;
            let m = measured_in::<4>(inputs)?;
            let r = heating::convective_heat_flux_enthalpy_u(&s, m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `heating::convective_heat_flux_enthalpy_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_convective_heat_flux_enthalpy_propagate(
    set_key: *const u8,
    set_key_len: usize,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = convective_set(set_key, set_key_len)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = heating::convective_heat_flux_enthalpy_propagate(&s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::fay_riddell_heat_flux_u`: `inputs` has 10 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_fay_riddell_heat_flux_u(
    set_key: *const u8,
    set_key_len: usize,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            only_set(set_key, set_key_len, FAY_RIDDELL_1958.key)?;
            let m = measured_in::<10>(inputs)?;
            let r = heating::fay_riddell_heat_flux_u(
                &FAY_RIDDELL_1958,
                m[0],
                m[1],
                m[2],
                m[3],
                m[4],
                m[5],
                m[6],
                m[7],
                m[8],
                m[9],
            )?;
            put(out, r.into())
        })
    }
}

/// `heating::fay_riddell_heat_flux_propagate`: `values` and `std_devs` have 10 doubles; `correlation` has 100 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (10 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_fay_riddell_heat_flux_propagate(
    set_key: *const u8,
    set_key_len: usize,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            only_set(set_key, set_key_len, FAY_RIDDELL_1958.key)?;
            let v = array_in::<10>(values)?;
            let d = array_in::<10>(std_devs)?;
            let c = corr_in::<10>(correlation)?;
            let r =
                heating::fay_riddell_heat_flux_propagate(&FAY_RIDDELL_1958, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::radiative_equilibrium_temperature_u`: `inputs` has 2 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_radiative_equilibrium_temperature_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<2>(inputs)?;
            let r = heating::radiative_equilibrium_temperature_u(s, m[0], m[1])?;
            put(out, r.into())
        })
    }
}

/// `heating::radiative_equilibrium_temperature_propagate`: `values` and `std_devs` have 2 doubles; `correlation` has 4 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (2 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_radiative_equilibrium_temperature_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<2>(values)?;
            let d = array_in::<2>(std_devs)?;
            let c = corr_in::<2>(correlation)?;
            let r = heating::radiative_equilibrium_temperature_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::newtonian_velocity_gradient_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_newtonian_velocity_gradient_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<4>(inputs)?;
            let r = heating::newtonian_velocity_gradient_u(m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `heating::newtonian_velocity_gradient_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_newtonian_velocity_gradient_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = heating::newtonian_velocity_gradient_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::radiative_heat_flux_venus_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_radiative_heat_flux_venus_u(
    set_key: *const u8,
    set_key_len: usize,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            only_set(set_key, set_key_len, VENUS_RADIATIVE.key)?;
            let m = measured_in::<3>(inputs)?;
            let r = heating::radiative_heat_flux_venus_u(&VENUS_RADIATIVE, m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `heating::radiative_heat_flux_venus_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_radiative_heat_flux_venus_propagate(
    set_key: *const u8,
    set_key_len: usize,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            only_set(set_key, set_key_len, VENUS_RADIATIVE.key)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r =
                heating::radiative_heat_flux_venus_propagate(&VENUS_RADIATIVE, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::ablated_mass_per_area_u`: `inputs` has 2 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_ablated_mass_per_area_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<2>(inputs)?;
            let r = heating::ablated_mass_per_area_u(m[0], m[1])?;
            put(out, r.into())
        })
    }
}

/// `heating::ablated_mass_per_area_propagate`: `values` and `std_devs` have 2 doubles; `correlation` has 4 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (2 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_ablated_mass_per_area_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<2>(values)?;
            let d = array_in::<2>(std_devs)?;
            let c = corr_in::<2>(correlation)?;
            let r = heating::ablated_mass_per_area_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::recession_depth_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_recession_depth_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<3>(inputs)?;
            let r = heating::recession_depth_u(m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `heating::recession_depth_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_recession_depth_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = heating::recession_depth_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `heating::shock_standoff_ratio_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_shock_standoff_ratio_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<3>(inputs)?;
            let r = heating::shock_standoff_ratio_u(m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `heating::shock_standoff_ratio_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_heating_shock_standoff_ratio_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = heating::shock_standoff_ratio_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `parachute::descent_rate_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_descent_rate_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<4>(inputs)?;
            let r = parachute::descent_rate_u(m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `parachute::descent_rate_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_descent_rate_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = parachute::descent_rate_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `parachute::drag_area_for_rate_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_drag_area_for_rate_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<4>(inputs)?;
            let r = parachute::drag_area_for_rate_u(m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `parachute::drag_area_for_rate_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_drag_area_for_rate_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = parachute::drag_area_for_rate_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `parachute::canopy_diameter_u`: `inputs` has 2 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_canopy_diameter_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<2>(inputs)?;
            let r = parachute::canopy_diameter_u(m[0], m[1])?;
            put(out, r.into())
        })
    }
}

/// `parachute::canopy_diameter_propagate`: `values` and `std_devs` have 2 doubles; `correlation` has 4 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (2 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_canopy_diameter_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<2>(values)?;
            let d = array_in::<2>(std_devs)?;
            let c = corr_in::<2>(correlation)?;
            let r = parachute::canopy_diameter_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `parachute::filling_time_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_filling_time_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<3>(inputs)?;
            let r = parachute::filling_time_u(m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `parachute::filling_time_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_filling_time_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = parachute::filling_time_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `parachute::opening_load_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_opening_load_u(
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let m = measured_in::<4>(inputs)?;
            let r = parachute::opening_load_u(m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `parachute::opening_load_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_opening_load_propagate(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = parachute::opening_load_propagate(&v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `parachute::opening_load_g_u`: `inputs` has 5 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_opening_load_g_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<5>(inputs)?;
            let r = parachute::opening_load_g_u(s, m[0], m[1], m[2], m[3], m[4])?;
            put(out, r.into())
        })
    }
}

/// `parachute::opening_load_g_propagate`: `values` and `std_devs` have 5 doubles; `correlation` has 25 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (5 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_parachute_opening_load_g_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<5>(values)?;
            let d = array_in::<5>(std_devs)?;
            let c = corr_in::<5>(correlation)?;
            let r = parachute::opening_load_g_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `plasma::ionization_fraction_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_ionization_fraction_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<4>(inputs)?;
            let r = plasma::ionization_fraction_u(s, m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `plasma::ionization_fraction_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_ionization_fraction_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = plasma::ionization_fraction_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `plasma::electron_density_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_electron_density_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<4>(inputs)?;
            let r = plasma::electron_density_u(s, m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `plasma::electron_density_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_electron_density_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = plasma::electron_density_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `plasma::plasma_frequency_u`: `inputs` has 1 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_frequency_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<1>(inputs)?;
            let r = plasma::plasma_frequency_u(s, m[0])?;
            put(out, r.into())
        })
    }
}

/// `plasma::plasma_frequency_propagate`: `values` and `std_devs` have 1 doubles; `correlation` has 1 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (1 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_frequency_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<1>(values)?;
            let d = array_in::<1>(std_devs)?;
            let c = corr_in::<1>(correlation)?;
            let r = plasma::plasma_frequency_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `plasma::critical_electron_density_u`: `inputs` has 1 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_critical_electron_density_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<1>(inputs)?;
            let r = plasma::critical_electron_density_u(s, m[0])?;
            put(out, r.into())
        })
    }
}

/// `plasma::critical_electron_density_propagate`: `values` and `std_devs` have 1 doubles; `correlation` has 1 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (1 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_critical_electron_density_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<1>(values)?;
            let d = array_in::<1>(std_devs)?;
            let c = corr_in::<1>(correlation)?;
            let r = plasma::critical_electron_density_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `plasma::debye_length_u`: `inputs` has 2 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_debye_length_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<2>(inputs)?;
            let r = plasma::debye_length_u(s, m[0], m[1])?;
            put(out, r.into())
        })
    }
}

/// `plasma::debye_length_propagate`: `values` and `std_devs` have 2 doubles; `correlation` has 4 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (2 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_debye_length_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<2>(values)?;
            let d = array_in::<2>(std_devs)?;
            let c = corr_in::<2>(correlation)?;
            let r = plasma::debye_length_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `plasma::plasma_attenuation_db_per_m_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_attenuation_db_per_m_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<3>(inputs)?;
            let r = plasma::plasma_attenuation_db_per_m_u(s, m[0], m[1], m[2])?;
            put(out, r.into())
        })
    }
}

/// `plasma::plasma_attenuation_db_per_m_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_attenuation_db_per_m_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = plasma::plasma_attenuation_db_per_m_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `plasma::layer_attenuation_db_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_layer_attenuation_db_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<4>(inputs)?;
            let r = plasma::layer_attenuation_db_u(s, m[0], m[1], m[2], m[3])?;
            put(out, r.into())
        })
    }
}

/// `plasma::layer_attenuation_db_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_layer_attenuation_db_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<4>(values)?;
            let d = array_in::<4>(std_devs)?;
            let c = corr_in::<4>(correlation)?;
            let r = plasma::layer_attenuation_db_propagate(s, &v, &d, c.as_ref())?;
            put(out, r.output.into())?;
            grad_out(gradient, &r.gradient)
        })
    }
}

/// `plasma::plasma_refractive_index_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes two results (real, imaginary) to `out`; a warning is a field of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_refractive_index_u(
    settings: *const Settings,
    inputs: *const RmEdlMeasured,
    out: *mut RmEdlUncertain,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            let s = settings_ref(settings)?;
            let m = measured_in::<3>(inputs)?;
            let r = plasma::plasma_refractive_index_u(s, m[0], m[1], m[2])?;
            put(out, r.0.into())?;
            put(out.add(1), r.1.into())
        })
    }
}

/// `plasma::plasma_refractive_index_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (6 doubles, first the real part).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_edl_plasma_plasma_refractive_index_propagate(
    settings: *const Settings,
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out: *mut RmEdlUncertain,
    gradient: *mut f64,
    detail: *mut RmEdlDetail,
) -> i32 {
    // SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.
    unsafe {
        guard(detail, || {
            need(out)?;
            need(gradient)?;
            let s = settings_ref(settings)?;
            let v = array_in::<3>(values)?;
            let d = array_in::<3>(std_devs)?;
            let c = corr_in::<3>(correlation)?;
            let r = plasma::plasma_refractive_index_propagate(s, &v, &d, c.as_ref())?;
            put(out, r[0].output.into())?;
            put(out.add(1), r[1].output.into())?;
            grad_out(gradient, &r[0].gradient)?;
            grad_out(gradient.add(3), &r[1].gradient)
        })
    }
}
