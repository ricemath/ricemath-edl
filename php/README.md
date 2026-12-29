# PHP package

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

The package `ricemath/edl` calls the C library for atmospheric entry, heating,
radio blackout and parachute descent. PHP 8.2 or later and the FFI extension are required.
No release is on Packagist. Use a local copy of this repository.

## Install

Copy the `php/` folder to your project, and build the C library from the repository root:

```sh
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-edl-capi
```

Set `RICEMATH_EDL_LIB` to the full path of `libricemath_edl_capi.so` in `target/release/`.
On macOS use the `.dylib` file; on Windows use `ricemath_edl_capi.dll`.
The loader tries this path first, then `php/lib/`, then the system library search.
A loader exception lists each attempted path.

Add a Composer path repository to your application, then run `composer update`:

```json
{
  "repositories": [{"type": "path", "url": "php"}],
  "require": {"ricemath/edl": "@dev"}
}
```

Composer loads the package through `vendor/autoload.php`. You can also load
`php/src/autoload.php` directly, as in the example below.
For a command line program use `php -d ffi.enable=1 example.php`.
For a web server, set `ffi.enable=true` in its PHP configuration and restart it.
The setting `ffi.enable=preload` restricts FFI creation to preloaded scripts.
This package creates its FFI object at the first call: use `ffi.enable=true`
for request-time calls, or make all FFI calls in the preload script.
Do not assume that preloading the PHP classes enables request-time FFI creation.

## Example

Run this program from the repository root with the library path set:

```php
<?php
declare(strict_types=1);
require 'php/src/autoload.php';
use RiceMath\Edl\Edl;

printf("descent rate: %.4f m/s\n", Edl::parachute_descent_rate(100.0, 9.80665, 1.225, 40.0));
```

Output:

```text
descent rate: 6.3267 m/s
```

## Results and errors

Methods are static on `RiceMath\Edl\Edl`. Use the C name without `rm_edl_`.
Inputs and results use SI units. Another unit is in the argument name.
An entry angle below the horizon is negative. PHP `float` is a C `double`;
the C interface has no separate single-precision calls or replay columns.

A plain call returns a number or a readonly record. For an uncertain call (`_u`),
pass an array of `new RiceMath\Edl\Measured(value, std_dev)` in the plain input order.
The result is a readonly `Uncertain` with `value`, `std_dev`, `warning_kind` and
`warning_input`. The standard deviation has the unit of the result.
A warning kind of 0 means no note, 1 means near a limit, and 2 means outside the calibration.
`warning_input` names the input for the note. A note does not mean that the call failed.
For example, use `Edl::parachute_descent_rate_u($inputs)` for uncertain descent speed.

The `_propagate` form accepts value, standard deviation and correlation arrays;
the correlation array has N by N entries in row order. It returns a readonly
`Result` with `values['out']` and `values['gradient']`. A complex result is an array
with real and imaginary parts, in that order. A plain complex call returns a
`Result` with `values['out_re']` and `values['out_im']`.
Batch calls take equal-length arrays and return an array, including for zero or one item.
All arrays must be flat. Length faults raise an exception before C reads the arrays.

Use `Edl::settings_default()` to make independent settings. Pass this object to
`_with` calls or other calls that name `settings`. Setting changes affect this object only.
`settings_yaml()` returns text; `settings_fingerprint()` returns 16 hexadecimal digits.
A deployment limit is a readonly `DeploymentLimits` record. Other record field names
match the C header, such as `east_m`, `north_m` and `time_s` for wind drift.

Catch `RiceMath\Edl\EdlException`. Its `kind` is an `ErrorKind` enum. Read `argument`
and `reason` to find the bad input. For config text, `line` starts at 1 and `start`
and `end` give the byte range. For a batch fault, `badIndex` gives the C index.
The exception message contains the kind, argument and reason.

## Functions

The table uses the terms of [the function page](../docs/pages/functions.md).
The plain, settings, and uncertain forms share a row. Array calls have their own rows.
Arguments with unit names use those units; a ratio, count or flag has unit 1.
Text and settings records have no physical unit. See the C header for the full signatures.

<!-- BEGIN GENERATED FUNCTIONS -->
| Call | Inputs and result |
|---|---|
| `settings_size(...)` | The size in bytes of the settings block. |
| `settings_align(...)` | The alignment in bytes of the settings block. |
| `settings_default(...)` | Writes the default settings to the block `out` of the caller (`rm_edl_settings_size` bytes, aligned to `rm_edl_settings_align`). |
| `settings_get(...)` | Reads a number by key. The key `name_sd` gives the standard deviation of `name` as `value`. |
| `settings_set(...)` | Sets a number by key, with its value and standard deviation. For `name_sd`, `value` is the standard deviation. |
| `settings_set_fraction(...)` | Sets a number by key to the fraction `num/den`. |
| `settings_set_named(...)` | Selects a named set for a set field. |
| `settings_apply_yaml(...)` | Applies the text of a `.yml` file; writes the number of lines applied to `applied`. |
| `settings_apply_env_text(...)` | Applies the text of a `.env` file; writes the number of lines applied to `applied`. |
| `settings_apply_env_var(...)` | Applies one environment variable; `applied` is 1, or 0 when the name is not for this library. |
| `settings_yaml(...)` | Writes the settings as config text to `buf` (`cap` bytes, no terminating NUL) and the needed size in bytes to `needed`. When `needed` is more than `cap`, the text is cut and not complete. |
| `settings_fingerprint(...)` | The fingerprint (FNV-1a, 64 bit) of the config text of the settings. |
| `settings_validate(...)` | Checks that each value is finite and in its range. |
| `settings_info_count(...)` | The number of entries of the list of settings. |
| `settings_info(...)` | The entry `index` of the list of settings: key, unit, citation, locator and text. |
| `heating_convective_heat_flux(...)`, `heating_convective_heat_flux_u(...)`, `heating_convective_heat_flux_propagate(...)` | kg/m^3, m/s, m; result W/m^2. Stagnation-point convective heat flux in W/m^2, `k sqrt(rho/R_n) V^3`. `set_key` is a key such as `sutton_graves_mars` or `tr_r376_air`. |
| `heating_convective_heat_flux_enthalpy(...)`, `heating_convective_heat_flux_enthalpy_u(...)`, `heating_convective_heat_flux_enthalpy_propagate(...)` | Pa, m, J/kg, J/kg; result W/m^2. Convective heat flux in W/m^2 of the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`. |
| `heating_mixture_coefficient(...)` | kg s^-1 m^-3/2 atm^-1/2, mass fractions. The coefficient `K` of a gas mixture: `count` base gases, each with a set key (pointer in `keys`, length in `key_lens`) and a mass fraction in `mass_fractions`. |
| `heating_newtonian_velocity_gradient(...)`, `heating_newtonian_velocity_gradient_u(...)`, `heating_newtonian_velocity_gradient_propagate(...)` | m, Pa, Pa, kg/m^3; result 1/s. Newtonian velocity gradient at the stagnation point in 1/s. |
| `heating_fay_riddell_heat_flux(...)`, `heating_fay_riddell_heat_flux_with(...)`, `heating_fay_riddell_heat_flux_u(...)`, `heating_fay_riddell_heat_flux_propagate(...)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2. Fay and Riddell heat flux in W/m^2 with the set `fay_riddell_1958`. |
| `heating_radiative_heat_flux_venus(...)`, `heating_radiative_heat_flux_venus_with(...)`, `heating_radiative_heat_flux_venus_u(...)`, `heating_radiative_heat_flux_venus_propagate(...)` | kg/m^3, m/s, m; result W/m^2. Radiative heat flux for Venus entry in W/m^2 (speed up to 12000 m/s, nose radius 0.20 to 0.75 m). |
| `heating_radiative_equilibrium_temperature(...)`, `heating_radiative_equilibrium_temperature_with(...)`, `heating_radiative_equilibrium_temperature_u(...)`, `heating_radiative_equilibrium_temperature_propagate(...)` | W/m^2, 1; result K. Radiative equilibrium wall temperature in K with the default settings. |
| `heating_ablated_mass_per_area(...)`, `heating_ablated_mass_per_area_u(...)`, `heating_ablated_mass_per_area_propagate(...)` | J/m^2, J/kg; result kg/m^2. Ablated mass per area in kg/m^2, `Q/q*`. |
| `heating_recession_depth(...)`, `heating_recession_depth_u(...)`, `heating_recession_depth_propagate(...)` | J/m^2, J/kg, kg/m^3; result m. Recession depth in m, `Q/(q* rho)`. |
| `heating_shock_standoff_ratio(...)`, `heating_shock_standoff_ratio_u(...)`, `heating_shock_standoff_ratio_propagate(...)` | 1, 1, 1; result 1. Shock standoff ratio `a exp(b/M^2)` for a Mach number above 1; `a` and `b` have no default. |
| `plasma_ionization_fraction(...)`, `plasma_ionization_fraction_with(...)`, `plasma_ionization_fraction_u(...)`, `plasma_ionization_fraction_propagate(...)` | K, Pa, eV, no unit; result no unit. Saha ionization fraction in (0, 1) of one kind of atom. |
| `plasma_electron_density(...)`, `plasma_electron_density_with(...)`, `plasma_electron_density_u(...)`, `plasma_electron_density_propagate(...)` | K, Pa, eV, no unit; result 1/m^3. Electron density in 1/m^3 from the Saha equation. |
| `plasma_plasma_frequency(...)`, `plasma_plasma_frequency_with(...)`, `plasma_plasma_frequency_u(...)`, `plasma_plasma_frequency_propagate(...)` | 1/m^3; result Hz. Plasma frequency in Hz. |
| `plasma_critical_electron_density(...)`, `plasma_critical_electron_density_with(...)`, `plasma_critical_electron_density_u(...)`, `plasma_critical_electron_density_propagate(...)` | Hz; result 1/m^3. Electron density in 1/m^3 at which the plasma frequency equals `frequency_hz`. |
| `plasma_debye_length(...)`, `plasma_debye_length_with(...)`, `plasma_debye_length_u(...)`, `plasma_debye_length_propagate(...)` | K, 1/m^3; result m. Debye length in m. |
| `plasma_plasma_attenuation_db_per_m(...)`, `plasma_plasma_attenuation_db_per_m_with(...)`, `plasma_plasma_attenuation_db_per_m_u(...)`, `plasma_plasma_attenuation_db_per_m_propagate(...)` | 1/m^3, Hz, 1/s; result dB/m. Attenuation of a wave in a plasma in dB/m. |
| `plasma_layer_attenuation_db(...)`, `plasma_layer_attenuation_db_with(...)`, `plasma_layer_attenuation_db_u(...)`, `plasma_layer_attenuation_db_propagate(...)` | 1/m^3, Hz, 1/s, m; result dB. Attenuation in dB of a layer of constant density. |
| `plasma_plasma_refractive_index(...)`, `plasma_plasma_refractive_index_with(...)`, `plasma_plasma_refractive_index_u(...)`, `plasma_plasma_refractive_index_propagate(...)` | 1/m^3, Hz, 1/s; result no unit. Refractive index of a cold plasma: real part to `out_re`, imaginary part (at most 0) to `out_im`. |
| `plasma_is_blacked_out(...)`, `plasma_is_blacked_out_with(...)` | 1/m^3, Hz; result flag. Writes 1 to `out_flag` when the frequency is below the plasma frequency (blackout), else 0. |
| `parachute_descent_rate(...)`, `parachute_descent_rate_u(...)`, `parachute_descent_rate_propagate(...)` | kg, m/s^2, kg/m^3, m^2; result m/s. Steady descent rate in m/s. |
| `parachute_drag_area_for_rate(...)`, `parachute_drag_area_for_rate_u(...)`, `parachute_drag_area_for_rate_propagate(...)` | kg, m/s^2, kg/m^3, m/s; result m^2. Drag area in m^2 for a steady descent rate. |
| `parachute_canopy_diameter(...)`, `parachute_canopy_diameter_u(...)`, `parachute_canopy_diameter_propagate(...)` | m^2, none; result m. Nominal canopy diameter in m. |
| `parachute_filling_time(...)`, `parachute_filling_time_u(...)`, `parachute_filling_time_propagate(...)` | none, m, m/s; result s. Filling time in s. |
| `parachute_opening_load(...)`, `parachute_opening_load_u(...)`, `parachute_opening_load_propagate(...)` | Pa, m^2, none, none; result N. Opening load in N. |
| `parachute_opening_load_g(...)`, `parachute_opening_load_g_with(...)`, `parachute_opening_load_g_u(...)`, `parachute_opening_load_g_propagate(...)` | Pa, m^2, none, none, kg; result g. Opening load as a multiple of standard gravity. |
| `parachute_within_deployment_limits(...)` | none, Pa. Checks a Mach number and a dynamic pressure against the limits of the caller. |
| `parachute_wind_drift(...)` | m, m/s, m/s, m/s; result m, m, s. Drift over `count` layers: heights in m, descent rates in m/s, wind east and north in m/s (four arrays of `count` doubles). |
| `parachute_landing_ellipse(...)` | m^2, none; result m, m, rad, none. Ellipse of `k` standard deviations of a 2 by 2 covariance in m^2: `covariance_m2` has 4 doubles, row by row. |
| `entry_ballistic_coefficient(...)`, `entry_ballistic_coefficient_u(...)`, `entry_ballistic_coefficient_propagate(...)` | mass kg, drag_coefficient 1, area m^2; result kg/m^2. beta = m / (Cd A) |
| `entry_ballistic_entry_speed(...)`, `entry_ballistic_entry_speed_u(...)`, `entry_ballistic_entry_speed_propagate(...)` | m/s, rad, kg/m^3, m, kg/m^2. V = V_E exp(rho H / (2 beta sin g_E)) |
| `entry_ballistic_peak_deceleration(...)`, `entry_ballistic_peak_deceleration_u(...)`, `entry_ballistic_peak_deceleration_propagate(...)` | m/s, rad, m; result m/s^2. a = -V_E^2 sin g_E / (2 e H) |
| `entry_ballistic_peak_deceleration_g(...)`, `entry_ballistic_peak_deceleration_g_u(...)`, `entry_ballistic_peak_deceleration_g_propagate(...)` | m/s, rad, m; result g. a / g_0 with a the peak deceleration |
| `entry_ballistic_peak_density(...)`, `entry_ballistic_peak_density_u(...)`, `entry_ballistic_peak_density_propagate(...)` | kg/m^2, rad, m; result kg/m^3. rho = -beta sin g_E / H |
| `entry_ballistic_peak_speed(...)`, `entry_ballistic_peak_speed_u(...)`, `entry_ballistic_peak_speed_propagate(...)` | m/s. V = V_E exp(-1/2) |
| `entry_glide_speed(...)`, `entry_glide_speed_u(...)`, `entry_glide_speed_propagate(...)` | m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s. V = sqrt(g r / (1 + rho r ld cos(sigma) / (2 beta))) |
| `entry_glide_range(...)`, `entry_glide_range_u(...)`, `entry_glide_range_propagate(...)` | m, m/s^2, m/s, 1; result m. L = (r/2) ld ln(1 / (1 - V^2/(g r))) |
| `entry_ballistic_entry_speed_batch(...)` | m/s, rad, kg/m^3, m, kg/m^2. Ballistic entry speed in m/s at the density of each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. |
| `heating_convective_heat_flux_batch(...)` | kg/m^3, m/s, m; result W/m^2. Stagnation-point convective heat flux in W/m^2 for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. |
| `plasma_plasma_attenuation_db_per_m_batch(...)` | 1/m^3, Hz, 1/s; result dB/m. Plasma attenuation in dB/m for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. |
| `plasma_plasma_frequency_batch(...)` | 1/m^3; result Hz. Plasma frequency in Hz for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. |
| `parachute_descent_rate_batch(...)` | kg, m/s^2, kg/m^3, m^2; result m/s. Steady descent rate in m/s for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. |
| `parachute_drag_area_for_rate_batch(...)` | kg, m/s^2, kg/m^3, m/s; result m^2. Drag area in m^2 for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. |
| `parachute_canopy_diameter_batch(...)` | m^2, none; result m. Nominal canopy diameter in m for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. |
| `parachute_filling_time_batch(...)` | none, m, m/s; result s. Filling time in s for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. |
<!-- END GENERATED FUNCTIONS -->

## Release notes

- 0.1.0 (not released): PHP FFI calls, readonly results, C error details,
  independent settings, array calls, generated declarations and replay tests.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
