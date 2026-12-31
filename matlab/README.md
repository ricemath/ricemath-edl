# ricemath.edl for MATLAB and GNU Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Formulas for atmospheric entry, heating, radio blackout and parachute descent, for MATLAB and GNU Octave.
The package calls the C library of the Rust crate `ricemath-edl` through one MEX file. It gives plain numbers.
This package is not published yet; you install it from the source folder.

## Install

1. Build the C library: `cargo build --release -p ricemath-edl-capi` (the folder `target/release` then holds `libricemath_edl_capi.so`).
2. Build the MEX file: `sh matlab/build.sh matlab/build target/release`. It needs `mkoctfile` of GNU Octave.
3. Add two folders to the path: `addpath('matlab/build'); addpath('matlab');`. The folder `matlab` holds the package folder `+ricemath/+edl`.

Then call a function with its full name, for example `ricemath.edl.descent_rate(...)`.
To use a short name, write `import ricemath.edl.*`.

## Example

The code is in `matlab/examples/example.m`. Its output is in `matlab/examples/example.expected`.

```matlab
rate = ricemath.edl.descent_rate(100, 9.80665, 1.225, 40);
printf('descent rate %.4f m/s\n', rate);
[~, u] = ricemath.edl.descent_rate(100, 9.80665, 1.225, 40, 'StdDev', [1 0 0 0]);
printf('with uncertainty %.4f +- %.4f m/s\n', u.value, u.std_dev);
s = ricemath.edl.settings_set(ricemath.edl.settings_default(), 'standard_gravity', 9.81, 0.01);
[v, e] = ricemath.edl.settings_get(s, 'standard_gravity');
printf('standard_gravity %.2f +- %.2f\n', v, e);
try
  ricemath.edl.descent_rate(-1, 9.80665, 1.225, 40);
catch err
  printf('error %s\n', err.identifier);
end
```

Output:

```
descent rate 6.3267 m/s
with uncertainty 6.3267 +- 0.0316 m/s
standard_gravity 9.81 +- 0.01
error ricemath:edl:OutOfRange
```

## Calls

- Each function takes numbers as inputs, in the order of the lists below. All inputs use SI units, unless the name of the input gives another unit.
- Arrays work element by element. An input of one number goes with each element of an array. Arrays must have the same size.
- A function gives one result. With two outputs, `[y, u] = ...`, the second output is a struct with `value`, `std_dev` and `warning`.
- `plasma_refractive_index` gives a complex number: the real and the imaginary part.
- Give options after the inputs as name and value pairs: `'Settings'`, `'Calibration'`, `'StdDev'` and `'Correlation'`.

## Errors

A bad input stops the call with an error. The identifier of the error is `ricemath:edl:<kind>`, and the message names the argument.
Kinds: `OutOfRange` (a number is outside its valid range), `NotFinite`, `BadArgument`, `BadStdDev`, `BadCorrelation`,
`UnknownSet` (a wrong or missing calibration key), `UnknownKey`, `BadNumber`, `NegativeStdDev`, `BadSyntax`,
`TooDeep`, `DuplicateKey`, `DuplicateSection`, `NotSupported`, `Unavailable`, `LengthMismatch` and `Internal`.
With an array input, the message also gives the number of the element that failed.

```matlab
try
  ricemath.edl.descent_rate(-1, 9.80665, 1.225, 40);
catch err
  disp(err.identifier)    % ricemath:edl:OutOfRange
  disp(err.message)       % names the argument: mass
end
```

## Uncertainty

Give the standard deviation of each input with the option `'StdDev'`: a vector with one number for each input
(`0` for an exact input), or a cell array with one array for each input. Ask for a second output to get the result with its uncertainty:

```matlab
[y, u] = ricemath.edl.descent_rate(100, 9.80665, 1.225, 40, 'StdDev', [1 0 0 0]);
% u.value, u.std_dev and u.warning (text, empty when there is no warning)
```

The inputs are independent by default. Give the correlation of the inputs with `'Correlation'`, a square matrix with one row for each input and ones on the diagonal.
A warning is `NearLimit` (an input is near the edge of its range) or `OutsideCalibration`.
With no `'StdDev'` and no `'Correlation'`, the second output has a standard deviation of 0.

## Settings

A function that uses a constant of a paper takes the option `'Settings'`. A settings value is a `uint8` column that you pass around; do not change its bytes yourself.

| Call | What it does |
|---|---|
| `s = ricemath.edl.settings_default()` | the settings with the values of the library |
| `s = ricemath.edl.settings_from_file(path)` | the defaults with a YAML file applied (section `edl:`); an error names the file and the line |
| `s = ricemath.edl.settings_from_env()` | the defaults with the variables `RICEMATH_EDL_*` applied (`.` of a key is `__`) |
| `[s, n] = ricemath.edl.settings_apply_yaml(s, text)` | apply YAML text; `n` is the number of values that were set |
| `[s, n] = ricemath.edl.settings_apply_env_text(s, text)` | apply the text of a `.env` file |
| `s = ricemath.edl.settings_set(s, key, value, std_dev)` | set one number; `std_dev` is optional |
| `[value, std_dev] = ricemath.edl.settings_get(s, key)` | read one number |
| `ricemath.edl.settings_set_default(s)` | use `s` when a call has no `'Settings'` option; with no argument, go back to the library values |
| `text = ricemath.edl.settings_yaml(s)` | write the settings as YAML text |
| `t = ricemath.edl.settings_describe(s)` | a struct array with `key`, `unit`, `citation`, `value` and `std_dev` of each setting |

The package reads no file and no variable by itself. The order is: the values of the library, then what you apply, then the option of one call.
The list of keys is in `docs/pages/settings.md`.

## Functions

### Module entry

- `ballistic_coefficient(mass, drag_coefficient, area)`: beta = m / (Cd A). Inputs and units: mass kg, drag_coefficient 1, area m^2; result kg/m^2. Valid range: each argument above 0 and finite.
- `ballistic_entry_speed(entry_speed, entry_angle, density, scale_height, ballistic_coefficient)`: V = V_E exp(rho H / (2 beta sin g_E)). Inputs and units: m/s, rad, kg/m^3, m, kg/m^2. Valid range: entry_speed above 0; entry_angle from -pi/2 to below 0; density 0 or more; scale_height and beta above 0.
- `ballistic_peak_deceleration_g(entry_speed, entry_angle, scale_height)`: a / g_0 with a the peak deceleration. Inputs and units: m/s, rad, m; result g. Valid range: as ballistic_peak_deceleration. Accepts `'Settings'`.
- `ballistic_peak_deceleration(entry_speed, entry_angle, scale_height)`: a = -V_E^2 sin g_E / (2 e H). Inputs and units: m/s, rad, m; result m/s^2. Valid range: entry_speed above 0; entry_angle from -pi/2 to below 0; scale_height above 0.
- `ballistic_peak_density(ballistic_coefficient, entry_angle, scale_height)`: rho = -beta sin g_E / H. Inputs and units: kg/m^2, rad, m; result kg/m^3. Valid range: beta above 0; entry_angle from -pi/2 to below 0; scale_height above 0.
- `ballistic_peak_speed(entry_speed)`: V = V_E exp(-1/2). Inputs and units: m/s. Valid range: entry_speed above 0.
- `glide_range(radius, gravity, speed, ld)`: L = (r/2) ld ln(1 / (1 - V^2/(g r))). Inputs and units: m, m/s^2, m/s, 1; result m. Valid range: radius, gravity, speed above 0; ld 0 or more; V^2 below g r.
- `glide_speed(radius, gravity, density, ballistic_coefficient, ld, bank)`: V = sqrt(g r / (1 + rho r ld cos(sigma) / (2 beta))). Inputs and units: m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s. Valid range: radius, gravity, beta above 0; density and ld 0 or more; bank from -pi to pi; divisor above 0.

### Module heating

- `ablated_mass_per_area(heat_load, effective_heat_of_ablation)`: Ablated mass per area in kg/m^2, `Q/q*`. Inputs and units: J/m^2, J/kg; result kg/m^2. Valid range: both inputs above 0.
- `convective_heat_flux_enthalpy(stagnation_pressure, nose_radius, stagnation_enthalpy, wall_enthalpy)`: Convective heat flux in W/m^2 of the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`. Inputs and units: Pa, m, J/kg, J/kg; result W/m^2. Valid range: p_s and R_n above 0; 0 <= h_w < h_s; set of the form K. Option `'Calibration'` is needed.
- `convective_heat_flux(density, speed, nose_radius)`: Stagnation-point convective heat flux in W/m^2, `k sqrt(rho/R_n) V^3`. `set_key` is a key such as `sutton_graves_mars` or `tr_r376_air`. Inputs and units: kg/m^3, m/s, m; result W/m^2. Valid range: all inputs above 0. Option `'Calibration'` is needed.
- `fay_riddell_heat_flux(rho_e, mu_e, rho_w, mu_w, h_e, h_w, h_dissociation, prandtl, lewis, velocity_gradient)`: Fay and Riddell heat flux in W/m^2 with the set `fay_riddell_1958`. Inputs and units: kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2. Valid range: densities, viscosities, Pr, Le, velocity gradient above 0; 0 <= h_w < h_e; h_D >= 0; the bracket above 0. Option `'Calibration'` is optional (default `fay_riddell_1958`).
- `newtonian_velocity_gradient(nose_radius, p_e, p_inf, rho_e)`: Newtonian velocity gradient at the stagnation point in 1/s. Inputs and units: m, Pa, Pa, kg/m^3; result 1/s. Valid range: R_n and rho_e above 0; p_inf >= 0; p_e > p_inf.
- `radiative_equilibrium_temperature(heat_flux, emissivity)`: Radiative equilibrium wall temperature in K with the default settings. Inputs and units: W/m^2, 1; result K. Valid range: heat_flux above 0; emissivity above 0 and at most 1. Accepts `'Settings'`.
- `radiative_heat_flux_venus(density, speed, nose_radius)`: Radiative heat flux for Venus entry in W/m^2 (speed up to 12000 m/s, nose radius 0.20 to 0.75 m). Inputs and units: kg/m^3, m/s, m; result W/m^2. Valid range: density above 0; speed above 0 and at most 12000; nose radius 0.20 to 0.75 m; the fit holds for stagnation pressure 1 to 10 atm (not checked). Option `'Calibration'` is optional (default `venus_radiative`).
- `recession_depth(heat_load, effective_heat_of_ablation, density)`: Recession depth in m, `Q/(q* rho)`. Inputs and units: J/m^2, J/kg, kg/m^3; result m. Valid range: all inputs above 0.
- `shock_standoff_ratio(mach, a, b)`: Shock standoff ratio `a exp(b/M^2)` for a Mach number above 1; `a` and `b` have no default. Inputs and units: 1, 1, 1; result 1. Valid range: mach above 1; a above 0; b finite. The library has no numbers for a and b.

### Module plasma

- `critical_electron_density(frequency)`: Electron density in 1/m^3 at which the plasma frequency equals `frequency_hz`. Inputs and units: Hz; result 1/m^3. Valid range: frequency above 0. Accepts `'Settings'`.
- `debye_length(temperature, electron_density)`: Debye length in m. Inputs and units: K, 1/m^3; result m. Valid range: both inputs above 0. Accepts `'Settings'`.
- `electron_density(temperature, pressure, ionization_energy_ev, partition_ratio)`: Electron density in 1/m^3 from the Saha equation. Inputs and units: K, Pa, eV, no unit; result 1/m^3. Valid range: all inputs above 0. Accepts `'Settings'`.
- `ionization_fraction(temperature, pressure, ionization_energy_ev, partition_ratio)`: Saha ionization fraction in (0, 1) of one kind of atom. Inputs and units: K, Pa, eV, no unit; result no unit. Valid range: all inputs above 0. Accepts `'Settings'`.
- `layer_attenuation_db(electron_density, frequency, collision_frequency, thickness)`: Attenuation in dB of a layer of constant density. Inputs and units: 1/m^3, Hz, 1/s, m; result dB. Valid range: as plasma_refractive_index; thickness at least 0. Accepts `'Settings'`.
- `plasma_attenuation_db_per_m(electron_density, frequency, collision_frequency)`: Attenuation of a wave in a plasma in dB/m. Inputs and units: 1/m^3, Hz, 1/s; result dB/m. Valid range: as plasma_refractive_index. Accepts `'Settings'`.
- `plasma_frequency(electron_density)`: Plasma frequency in Hz. Inputs and units: 1/m^3; result Hz. Valid range: electron_density at least 0. Accepts `'Settings'`.
- `plasma_refractive_index(electron_density, frequency, collision_frequency)`: Refractive index of a cold plasma: real part to `out_re`, imaginary part (at most 0) to `out_im`. Inputs and units: 1/m^3, Hz, 1/s; result no unit. Valid range: electron_density and collision_frequency at least 0; frequency above 0. Accepts `'Settings'`.

### Module parachute

- `canopy_diameter(drag_area, drag_coefficient)`: Nominal canopy diameter in m. Inputs and units: m^2, none; result m. Valid range: both above 0.
- `descent_rate(mass, gravity, density, drag_area)`: Steady descent rate in m/s. Inputs and units: kg, m/s^2, kg/m^3, m^2; result m/s. Valid range: all arguments above 0.
- `drag_area_for_rate(mass, gravity, density, rate)`: Drag area in m^2 for a steady descent rate. Inputs and units: kg, m/s^2, kg/m^3, m/s; result m^2. Valid range: all arguments above 0.
- `filling_time(fill_constant, nominal_diameter, speed)`: Filling time in s. Inputs and units: none, m, m/s; result s. Valid range: all arguments above 0.
- `opening_load_g(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor, mass)`: Opening load as a multiple of standard gravity. Inputs and units: Pa, m^2, none, none, kg; result g. Valid range: as opening_load; mass above 0. Accepts `'Settings'`.
- `opening_load(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor)`: Opening load in N. Inputs and units: Pa, m^2, none, none; result N. Valid range: all above 0; X_1 up to and including 1.

A function with a calibration set takes the option `'Calibration'` with the key of the set. The sets are listed in `docs/pages/calibrations.md`.

## Release notes

- Not released. The first version has the 31 functions above with uncertainty forms and the settings calls.
- Not in this version: the batch calls, the budget calls and the functions that take a list or a record (`mixture_coefficient`, `wind_drift`, `landing_ellipse`, `within_deployment_limits`, `entry_rates`, `integrate_entry`, `entry_corridor`).

## Technical notes

The gate runs this code (`matlab/examples/example.m`) and compares the output with `matlab/examples/example.expected`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Records and blackout checks

These calls return records or flags rather than uncertain results. They take scalar
inputs unless an array is specified here. The C header's module prefixes are omitted.

| Call | Inputs and result |
| --- | --- |
| `[value, std_dev] = ricemath.edl.mixture_coefficient(keys, mass_fractions)` | A cell array of heating calibration keys and an equally long array of mass fractions; returns the mixture coefficient and its standard deviation. |
| `result = ricemath.edl.within_deployment_limits(mach, dynamic_pressure, limits)` | Dynamic pressure in Pa; `limits` has `mach_min`, `mach_max`, `dynamic_pressure_min_pa`, `dynamic_pressure_max_pa`. Returns logical fields `mach_min`, `mach_max`, `dynamic_pressure_min`, `dynamic_pressure_max`, `all`. Boundaries are inclusive. |
| `result = ricemath.edl.wind_drift(heights, rates, east, north)` | Equally long layer arrays: heights in m, descent rates and winds in m/s. Returns `east_m`, `north_m`, `time_s`. |
| `result = ricemath.edl.landing_ellipse(covariance, k)` | A 2 by 2 position covariance matrix in m^2 and a dimensionless scale. Returns `major_m`, `minor_m`, `angle_rad`, `share_inside`. |
| `flag = ricemath.edl.is_blacked_out(electron_density, frequency)` | Electron density in 1/m^3 and frequency in Hz; returns a logical flag. Accepts `'Settings', s` for the C `_with` form. Uses the program default settings otherwise. |

The eight C batch calls use the existing array forms of `ballistic_entry_speed`,
`convective_heat_flux`, `canopy_diameter`, `descent_rate`, `drag_area_for_rate`,
`filling_time`, `plasma_attenuation_db_per_m` and `plasma_frequency`.
They preserve the shape of array inputs and accept the same options as scalar calls.

### Exact settings and validation

| Call | What it does |
| --- | --- |
| `s = ricemath.edl.settings_set_fraction(s, key, numerator, denominator)` | Set an exact fraction. Both integers must be `int64` scalars; the denominator must be nonzero. Returns a changed copy. |
| `s = ricemath.edl.settings_set_named(s, key, set_key)` | Select a named constants or calibration set; returns a changed copy. |
| `valid = ricemath.edl.settings_validate(s)` | Return logical true for valid settings; raise a library error otherwise. |
| `fingerprint = ricemath.edl.settings_fingerprint(s)` | Return a `uint64` fingerprint without rounding it through a double. |
