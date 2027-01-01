# ricemath_edl for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

This package gives the functions of the ricemath-edl library to Fortran programs. The library has
mathematics for atmospheric entry, heating, parachutes and radio plasma. Each function uses SI units
and gives the same result as the Rust, C, Python and JavaScript versions of the library.

## Install

You need `gfortran` and the Fortran package manager `fpm`. Build the C library from the top folder of
the source, then build this package:

```sh
cargo build --release -p ricemath-edl-capi
cd fortran
fpm build --link-flag "-Wl,--no-as-needed -L../target/release -lricemath_edl_capi -Wl,-rpath,$PWD/../target/release -lm -ldl -lpthread"
```

In your program write `use ricemath_edl`.

## Example

```fortran
! The example of the user page: a descent rate, a plain call and a call with uncertainty.
program example
  use ricemath_edl
  implicit none
  type(uncertain) :: u
  real(dp) :: rate
  integer :: st
  character(len=200) :: msg
  rate = descent_rate(100.0_dp, 9.80665_dp, 1.225_dp, 40.0_dp)
  print '(a,f8.3,a)', 'descent rate: ', rate, ' m/s'
  u = descent_rate(measured(100.0_dp, 1.0_dp), measured(9.80665_dp, 0.0_dp), measured(1.225_dp, 0.01_dp), &
                   measured(40.0_dp, 2.0_dp))
  print '(a,f8.3,a,f8.3,a)', 'with uncertainty: ', u%value, ' +- ', u%std_dev, ' m/s'
  rate = descent_rate(-1.0_dp, 9.80665_dp, 1.225_dp, 40.0_dp, stat=st, errmsg=msg)
  print '(a,i0)', 'status of a wrong input: ', st
  print '(a)', trim(msg)
end program example
```

The output is:

```text
descent rate:    6.327 m/s
with uncertainty:    6.327 +-    0.163 m/s
status of a wrong input: 10
OutOfRange: argument is outside its range (key mass)
```

## Errors

Each function has two optional arguments, `stat` and `errmsg`. When you give `stat`, it is 0 after a
good call and a code of the library after a bad call (3 bad argument, 10 out of range, 11 not finite,
20 bad standard deviation, 21 bad correlation, 30 to 39 errors of config text). `errmsg` then holds the
kind, the reason and the name of the argument. When you do not give `stat`, a bad call stops the program
with the same text. After an error the scalar result is 0. Batch calls retain their completed output prefix.

## Uncertain numbers

Give each input as `measured(value, std_dev)`. The result is a `uncertain` with `value`, `std_dev`,
`warning_kind` (0 none, 1 near a limit, 2 outside the calibration) and `warning_input`. Give the optional
argument `correlation` (a square matrix, one row and one column for each input) when the inputs are not
independent. A function with two results (`plasma_refractive_index`) gives an array of two `uncertain`.

## Settings

A function that uses a constant of a paper has the optional arguments `settings` (a `settings_t`) and,
for a calibration, `calibration` (the key of a set). Without `settings` the default settings are used.

```fortran
type(settings_t) :: s
integer :: n
call s%init()                                  ! the defaults
call s%validate()                              ! check every setting
call s%set('standard_gravity', 9.81_dp, 0.01_dp)
n = s%apply_yaml('edl:' // new_line('a') // '  standard_gravity: 9.8' // new_line('a'))
n = s%apply_file('settings.yaml')             ! settings from a file
n = s%apply_env()                              ! variables RICEMATH_EDL_<KEY> and RICEMATH_EDL_<KEY>_SD
call set_default(s)                            ! use s when a call has no settings argument
print '(a)', s%yaml()                          ! write as YAML
print '(a)', s%describe()                      ! each key with value, unit and citation
```

`apply_env` reads one variable for each key of the library; a `.` of a key is written `__`. The
rules of the config text are the rules of the library; the same cases are tested in each language.

## Functions

Arguments in the order of the call. Each function has a form for plain numbers and a form for
`measured` numbers; both have the name below.

- `ablated_mass_per_area(heat_load, effective_heat_of_ablation)`: inputs and units: J/m^2, J/kg; result kg/m^2.
- `ballistic_coefficient(mass, drag_coefficient, area)`: inputs and units: mass kg, drag_coefficient 1, area m^2; result kg/m^2.
- `ballistic_entry_speed(entry_speed, entry_angle, density, scale_height, ballistic_coefficient)`: inputs and units: m/s, rad, kg/m^3, m, kg/m^2.
- `ballistic_peak_deceleration(entry_speed, entry_angle, scale_height)`: inputs and units: m/s, rad, m; result m/s^2.
- `ballistic_peak_deceleration_g(entry_speed, entry_angle, scale_height)`: inputs and units: m/s, rad, m; result g.
- `ballistic_peak_density(ballistic_coefficient, entry_angle, scale_height)`: inputs and units: kg/m^2, rad, m; result kg/m^3.
- `ballistic_peak_speed(entry_speed)`: inputs and units: m/s.
- `canopy_diameter(drag_area, drag_coefficient)`: inputs and units: m^2, none; result m.
- `convective_heat_flux(density, speed, nose_radius)`: inputs and units: kg/m^3, m/s, m; result W/m^2.
- `convective_heat_flux_enthalpy(stagnation_pressure, nose_radius, stagnation_enthalpy, wall_enthalpy)`: inputs and units: Pa, m, J/kg, J/kg; result W/m^2.
- `critical_electron_density(frequency)`: inputs and units: Hz; result 1/m^3.
- `debye_length(temperature, electron_density)`: inputs and units: K, 1/m^3; result m.
- `descent_rate(mass, gravity, density, drag_area)`: inputs and units: kg, m/s^2, kg/m^3, m^2; result m/s.
- `drag_area_for_rate(mass, gravity, density, rate)`: inputs and units: kg, m/s^2, kg/m^3, m/s; result m^2.
- `electron_density(temperature, pressure, ionization_energy_ev, partition_ratio)`: inputs and units: K, Pa, eV, no unit; result 1/m^3.
- `fay_riddell_heat_flux(rho_e, mu_e, rho_w, mu_w, h_e, h_w, h_dissociation, prandtl, lewis, velocity_gradient)`: inputs and units: kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2.
- `filling_time(fill_constant, nominal_diameter, speed)`: inputs and units: none, m, m/s; result s.
- `glide_range(radius, gravity, speed, ld)`: inputs and units: m, m/s^2, m/s, 1; result m.
- `glide_speed(radius, gravity, density, ballistic_coefficient, ld, bank)`: inputs and units: m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s.
- `ionization_fraction(temperature, pressure, ionization_energy_ev, partition_ratio)`: inputs and units: K, Pa, eV, no unit; result no unit.
- `is_blacked_out(electron_density_per_m3, frequency_hz)`: inputs and units: 1/m^3, Hz; result flag.
- `layer_attenuation_db(electron_density, frequency, collision_frequency, thickness)`: inputs and units: 1/m^3, Hz, 1/s, m; result dB.
- `newtonian_velocity_gradient(nose_radius, p_e, p_inf, rho_e)`: inputs and units: m, Pa, Pa, kg/m^3; result 1/s.
- `opening_load(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor)`: inputs and units: Pa, m^2, none, none; result N.
- `opening_load_g(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor, mass)`: inputs and units: Pa, m^2, none, none, kg; result g.
- `plasma_attenuation_db_per_m(electron_density, frequency, collision_frequency)`: inputs and units: 1/m^3, Hz, 1/s; result dB/m.
- `plasma_frequency(electron_density)`: inputs and units: 1/m^3; result Hz.
- `plasma_refractive_index(electron_density, frequency, collision_frequency)`: inputs and units: 1/m^3, Hz, 1/s; result no unit.
- `radiative_equilibrium_temperature(heat_flux, emissivity)`: inputs and units: W/m^2, 1; result K.
- `radiative_heat_flux_venus(density, speed, nose_radius)`: inputs and units: kg/m^3, m/s, m; result W/m^2.
- `recession_depth(heat_load, effective_heat_of_ablation, density)`: inputs and units: J/m^2, J/kg, kg/m^3; result m.
- `shock_standoff_ratio(mach, a, b)`: inputs and units: 1, 1, 1; result 1.

### Arrays and record results

These calls use plain numbers and the same optional `stat` and `errmsg` arguments.

- `mixture_coefficient(keys, mass_fractions)` returns a `measured` coefficient. `keys` is an array of calibration key strings.
- `within_deployment_limits(mach, dynamic_pressure_pa, limits)` takes a `deployment_limits(mach_min, mach_max, dynamic_pressure_min_pa, dynamic_pressure_max_pa)` and returns a `limit_check`. Its integer fields `mach_min`, `mach_max`, `dynamic_pressure_min`, `dynamic_pressure_max` and `all` are 1 when passed, 0 otherwise. Bounds are inclusive.
- `wind_drift(layer_heights_m, descent_rates_m_per_s, wind_east_m_per_s, wind_north_m_per_s)` returns a `wind_drift_t` with `east_m`, `north_m` and `time_s`.
- `landing_ellipse(covariance_m2, k)` takes a 2 by 2 covariance matrix and returns a `landing_ellipse_t` with `major_m`, `minor_m`, `angle_rad` and `share_inside`.
- `call s%validate(stat, errmsg)` validates a settings block. An uninitialised block uses the active defaults.

Batch calls take one array per input and write into the caller's `out` array. All arrays must
have equal lengths. Empty arrays succeed. Inputs and outputs may be strided slices.
`bad_index` is an optional integer output: 0 when no element failed, otherwise the one-based
index of the first failed element. Results before that index remain written; the failed element
and the remaining output remain unchanged. A length mismatch returns status 4 before writing output.

- `call ballistic_entry_speed_batch(entry_speed_m_per_s, entry_angle_rad, density_kg_per_m3, scale_height_m, ballistic_coefficient_kg_per_m2, out, bad_index, stat, errmsg)`
- `call convective_heat_flux_batch(density_kg_per_m3, speed_m_per_s, nose_radius_m, out, calibration, bad_index, stat, errmsg)`; `calibration` is required.
- `call plasma_attenuation_db_per_m_batch(electron_density_per_m3, frequency_hz, collision_frequency_hz, out, settings, bad_index, stat, errmsg)`
- `call plasma_frequency_batch(electron_density_per_m3, out, settings, bad_index, stat, errmsg)`
- `call descent_rate_batch(mass_kg, gravity_m_per_s2, density_kg_per_m3, drag_area_m2, out, bad_index, stat, errmsg)`
- `call drag_area_for_rate_batch(mass_kg, gravity_m_per_s2, density_kg_per_m3, rate_m_per_s, out, bad_index, stat, errmsg)`
- `call canopy_diameter_batch(drag_area_m2, drag_coefficient, out, bad_index, stat, errmsg)`
- `call filling_time_batch(fill_constant, nominal_diameter_m, speed_m_per_s, out, bad_index, stat, errmsg)`

`settings` is optional on the two plasma batch calls. Units match the scalar calls above.
After an error, record and mixture results are zero; batch output follows the prefix rule above.

## Release notes

- 0.1.0: first version. Plain and uncertain forms of the functions, settings, errors with `stat` and `errmsg`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
