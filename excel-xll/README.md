# ricemath EDL for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Functions for atmospheric entry, heating, radio blackout and parachute descent, for Microsoft Excel.
The add-in is an XLL file for 64-bit Excel on Windows. It calls the same C library as the other languages of
`ricemath-edl`, so a number in a cell is the same number as in Rust, Python or JavaScript.
The add-in is not published yet.

## What it does

- It gives each plain function of the library as a worksheet function with the name `RM_EDL_<MODULE>_<NAME>`.
- It gives the uncertain form of each function with the name ending `_U`. You give standard deviations, and it gives the result with its standard deviation.
- It reads settings (the constants of the papers) from a cell, from a file or from variables.

## Install from the source folder

You need Rust, the Rust target `x86_64-pc-windows-gnu`, and the cross compiler `x86_64-w64-mingw32-gcc`.
From the source folder run:

```sh
cargo build -p ricemath-edl-capi --target x86_64-pc-windows-gnu
sh excel-xll/build.sh target/excel-xll/ricemath_edl.xll
```

Then in Excel open File, Options, Add-ins, Go, Browse, and choose `ricemath_edl.xll`. The functions are in the category `ricemath EDL`.
The file has no other file to install. It does not change any file of your system.

## Example

Write this in a cell: `=RM_EDL_PARACHUTE_DESCENT_RATE(100, 9.80665, 1.225, 40)`. The arguments are the mass in kg, the gravity in m/s^2, the air density in kg/m^3 and the drag area in m^2. The cell shows 6.3267 (m/s).
These calls give this output:

```text
RM_EDL_PARACHUTE_DESCENT_RATE(100, 9.80665, 1.225, 40) = 6.3267
RM_EDL_PARACHUTE_DESCENT_RATE_U({100, 9.80665, 1.225, 40}, {1, 0, 0, 0}) = 6.3267, 0.0316, ""
RM_EDL_PARACHUTE_DESCENT_RATE(-1, 9.80665, 1.225, 40) = #NUM!
```

## How to read an error

- `#NUM!`: a number is not allowed. It is out of the range of the formula (for example a mass below 0), or it is not finite.
  Also a negative standard deviation or a wrong correlation gives `#NUM!`.
- `#VALUE!`: an argument has the wrong kind or the wrong size (a text where a number is needed, a range of the wrong length), a required calibration is missing or unknown, or a settings text is not valid.
- An empty cell is not a number. Give each number a value.

## How to give an uncertainty

Each `_U` function takes `values`, `std_devs`, an optional `correlation` and, when the plain function has one, a last argument (`settings` or `calibration`).

- `values` and `std_devs` are a row or a column with one cell for each input, in the order of the plain function. A standard deviation of 0 means an exact number.
- `correlation` is a square range with one row and one column for each input. Leave it empty for no correlation.
- The result is a row of three cells: the value, the standard deviation and the note. Write the formula as an array formula, or use `INDEX` to take one cell. The note is empty, or it is `near_limit: <input>` or `outside_calibration: <input>`.

## Settings

A function that uses a constant of a paper has a last argument `settings`. It is a text in the YAML form of the library (see `docs/pages/settings.md` of the source folder), for example `edl:` on the first line and `  constants.speed_of_light: 299792458` on the second line. Leave it empty for the defaults. A function with a calibration set takes the name of the set as `calibration` (for example `sutton_graves_mars`).

- `RM_EDL_SETTINGS_DEFAULTS`(): the default settings as YAML text.
- `RM_EDL_SETTINGS_FROM_FILE`(path): the settings after the YAML file of the path is applied to the defaults, as YAML text.
- `RM_EDL_SETTINGS_FROM_ENV`(): the settings after the variables `RICEMATH_EDL_*` of the Excel process are applied, as YAML text.
- `RM_EDL_SETTINGS_SET_DEFAULT`(settings): makes the text the default for all later calls and gives the new settings as YAML text. An empty text goes back to the library defaults. A wrong text changes nothing and gives `#VALUE!`.
- `RM_EDL_SETTINGS_YAML`(settings): the settings as YAML text (the defaults of the caller, then the text).
- `RM_EDL_SETTINGS_DESCRIBE`(key): for a key, its unit, source and meaning as one text. With no key, a table of the key, unit, source and meaning of each setting.

A cell holds at most 32767 characters, so a very long settings text gives `#VALUE!`.

## Functions

Each function has the arguments in the order shown. The unit of an input is in its name (`_m` metre, `_pa` pascal, `_k` kelvin, `_hz` hertz, `_per_m3` per cubic metre). The result units are the ones of the text of each function. SI units are used everywhere.

<!-- functions:begin -->

### Module entry

The C library has no plain call of this module in its header. Use the `_U` form; give standard deviations of 0 for exact numbers.

- `RM_EDL_ENTRY_BALLISTIC_COEFFICIENT_U`(values, std_devs, correlation): the uncertain form of `ballistic_coefficient`: `m / (Cd A)` in kg/m^2. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_ENTRY_BALLISTIC_ENTRY_SPEED_U`(values, std_devs, correlation): the uncertain form of `ballistic_entry_speed`: speed on a straight path, `V_E exp(rho H / (2 beta sin g_E))`. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_ENTRY_BALLISTIC_PEAK_DECELERATION_U`(values, std_devs, correlation): the uncertain form of `ballistic_peak_deceleration`: `-V_E^2 sin g_E / (2 e H)` in m/s^2; `ballistic_peak_deceleration_g` in g (setting `standard_gravity`). It gives a row of the value, the standard deviation and the note.
- `RM_EDL_ENTRY_BALLISTIC_PEAK_DECELERATION_G_U`(values, std_devs, correlation, settings): the uncertain form of `ballistic_peak_deceleration_g`: see the list of functions. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_ENTRY_BALLISTIC_PEAK_DENSITY_U`(values, std_devs, correlation): the uncertain form of `ballistic_peak_density`: density and speed (`V_E exp(-1/2)`) at the peak. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_ENTRY_BALLISTIC_PEAK_SPEED_U`(values, std_devs, correlation): the uncertain form of `ballistic_peak_speed`: see the list of functions. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_ENTRY_GLIDE_RANGE_U`(values, std_devs, correlation): the uncertain form of `glide_range`: see the list of functions. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_ENTRY_GLIDE_SPEED_U`(values, std_devs, correlation): the uncertain form of `glide_speed`: equilibrium glide at a small angle. It gives a row of the value, the standard deviation and the note.

### Module heating

- `RM_EDL_HEATING_ABLATED_MASS_PER_AREA`(heat_load_j_per_m2, effective_heat_of_ablation_j_per_kg): `Q/q*` in kg/m^2 and `Q/(q* rho)` in m
- `RM_EDL_HEATING_CONVECTIVE_HEAT_FLUX`(density_kg_per_m3, speed_m_per_s, nose_radius_m, calibration): `k sqrt(rho/R_n) V^3` in W/m^2. Sets: `sutton_graves_mars` and `tr_r376_air`, `_n2`, `_o2`, `_h2`, `_he`, `_ne`, `_ar`, `_co2`, `_nh3`, `_ch4`
- `RM_EDL_HEATING_CONVECTIVE_HEAT_FLUX_ENTHALPY`(stagnation_pressure_pa, nose_radius_m, stagnation_enthalpy_j_per_kg, wall_enthalpy_j_per_kg, calibration): the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`; `k = K / (2 sqrt(101325))` follows with `p_s = rho V^2`, `h_s = V^2/2`, `h_w = 0` (an approximation)
- `RM_EDL_HEATING_FAY_RIDDELL_HEAT_FLUX`(rho_e_kg_per_m3, mu_e_pa_s, rho_w_kg_per_m3, mu_w_pa_s, h_e_j_per_kg, h_w_j_per_kg, h_dissociation_j_per_kg, prandtl, lewis, velocity_gradient_per_s, calibration): Fay and Riddell 1958; `_with(&FAY_RIDDELL_1958, ...)` takes the set
- `RM_EDL_HEATING_NEWTONIAN_VELOCITY_GRADIENT`(nose_radius_m, edge_pressure_pa, free_stream_pressure_pa, edge_density_kg_per_m3): `(1/R_n) sqrt(2 (p_e - p_inf)/rho_e)` in 1/s
- `RM_EDL_HEATING_RADIATIVE_EQUILIBRIUM_TEMPERATURE`(heat_flux_w_per_m2, emissivity, settings): `(q/(eps sigma))^(1/4)` in K (setting `constants.stefan_boltzmann_constant`)
- `RM_EDL_HEATING_RADIATIVE_HEAT_FLUX_VENUS`(density_kg_per_m3, speed_m_per_s, nose_radius_m, calibration): `a V^b rho^1.2 R_n^0.49`, two speed ranges; error outside 12000 m/s and nose radius 0.20 to 0.75 m. The two parts do not meet exactly at 10028 m/s (the step is about 0.02 %)
- `RM_EDL_HEATING_RECESSION_DEPTH`(heat_load_j_per_m2, effective_heat_of_ablation_j_per_kg, density_kg_per_m3): see the list of functions
- `RM_EDL_HEATING_SHOCK_STANDOFF_RATIO`(mach, a, b): `a exp(b/M^2)`, Mach above 1; `a` and `b` have no default
- `RM_EDL_HEATING_ABLATED_MASS_PER_AREA_U`(values, std_devs, correlation): the uncertain form of `ablated_mass_per_area`: `Q/q*` in kg/m^2 and `Q/(q* rho)` in m. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_HEATING_CONVECTIVE_HEAT_FLUX_U`(values, std_devs, correlation, calibration): the uncertain form of `convective_heat_flux`: `k sqrt(rho/R_n) V^3` in W/m^2. Sets: `sutton_graves_mars` and `tr_r376_air`, `_n2`, `_o2`, `_h2`, `_he`, `_ne`, `_ar`, `_co2`, `_nh3`, `_ch4`. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_HEATING_CONVECTIVE_HEAT_FLUX_ENTHALPY_U`(values, std_devs, correlation, calibration): the uncertain form of `convective_heat_flux_enthalpy`: the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`; `k = K / (2 sqrt(101325))` follows with `p_s = rho V^2`, `h_s = V^2/2`, `h_w = 0` (an approximation). It gives a row of the value, the standard deviation and the note.
- `RM_EDL_HEATING_FAY_RIDDELL_HEAT_FLUX_U`(values, std_devs, correlation, calibration): the uncertain form of `fay_riddell_heat_flux`: Fay and Riddell 1958; `_with(&FAY_RIDDELL_1958, ...)` takes the set. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_HEATING_NEWTONIAN_VELOCITY_GRADIENT_U`(values, std_devs, correlation): the uncertain form of `newtonian_velocity_gradient`: `(1/R_n) sqrt(2 (p_e - p_inf)/rho_e)` in 1/s. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_HEATING_RADIATIVE_EQUILIBRIUM_TEMPERATURE_U`(values, std_devs, correlation, settings): the uncertain form of `radiative_equilibrium_temperature`: `(q/(eps sigma))^(1/4)` in K (setting `constants.stefan_boltzmann_constant`). It gives a row of the value, the standard deviation and the note.
- `RM_EDL_HEATING_RADIATIVE_HEAT_FLUX_VENUS_U`(values, std_devs, correlation, calibration): the uncertain form of `radiative_heat_flux_venus`: `a V^b rho^1.2 R_n^0.49`, two speed ranges; error outside 12000 m/s and nose radius 0.20 to 0.75 m. The two parts do not meet exactly at 10028 m/s (the step is about 0.02 %). It gives a row of the value, the standard deviation and the note.
- `RM_EDL_HEATING_RECESSION_DEPTH_U`(values, std_devs, correlation): the uncertain form of `recession_depth`: see the list of functions. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_HEATING_SHOCK_STANDOFF_RATIO_U`(values, std_devs, correlation): the uncertain form of `shock_standoff_ratio`: `a exp(b/M^2)`, Mach above 1; `a` and `b` have no default. It gives a row of the value, the standard deviation and the note.

### Module parachute

- `RM_EDL_PARACHUTE_CANOPY_DIAMETER`(drag_area_m2, drag_coefficient): `sqrt(4 CdS / (pi Cd))` in m
- `RM_EDL_PARACHUTE_DESCENT_RATE`(mass_kg, gravity_m_per_s2, density_kg_per_m3, drag_area_m2): `sqrt(2 m g / (rho CdS))` in m/s
- `RM_EDL_PARACHUTE_DRAG_AREA_FOR_RATE`(mass_kg, gravity_m_per_s2, density_kg_per_m3, rate_m_per_s): `2 m g / (rho v^2)` in m^2
- `RM_EDL_PARACHUTE_FILLING_TIME`(fill_constant, nominal_diameter_m, speed_m_per_s): `n D_0 / V` in s. The fill constant `n` depends on the canopy and has no default: take it from the data of the maker, from drop tests or from a handbook (Knacke, NWC TP 6575)
- `RM_EDL_PARACHUTE_OPENING_LOAD`(dynamic_pressure_pa, drag_area_m2, opening_load_factor, load_reduction_factor): `q CdS C_x X_1` in N. `C_x` and `X_1` have no default; `X_1` is above 0 and at most 1
- `RM_EDL_PARACHUTE_OPENING_LOAD_G`(dynamic_pressure_pa, drag_area_m2, opening_load_factor, load_reduction_factor, mass_kg, settings): the same load in g for a mass (setting `standard_gravity`)
- `RM_EDL_PARACHUTE_CANOPY_DIAMETER_U`(values, std_devs, correlation): the uncertain form of `canopy_diameter`: `sqrt(4 CdS / (pi Cd))` in m. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PARACHUTE_DESCENT_RATE_U`(values, std_devs, correlation): the uncertain form of `descent_rate`: `sqrt(2 m g / (rho CdS))` in m/s. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PARACHUTE_DRAG_AREA_FOR_RATE_U`(values, std_devs, correlation): the uncertain form of `drag_area_for_rate`: `2 m g / (rho v^2)` in m^2. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PARACHUTE_FILLING_TIME_U`(values, std_devs, correlation): the uncertain form of `filling_time`: `n D_0 / V` in s. The fill constant `n` depends on the canopy and has no default: take it from the data of the maker, from drop tests or from a handbook (Knacke, NWC TP 6575). It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PARACHUTE_OPENING_LOAD_U`(values, std_devs, correlation): the uncertain form of `opening_load`: `q CdS C_x X_1` in N. `C_x` and `X_1` have no default; `X_1` is above 0 and at most 1. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PARACHUTE_OPENING_LOAD_G_U`(values, std_devs, correlation, settings): the uncertain form of `opening_load_g`: the same load in g for a mass (setting `standard_gravity`). It gives a row of the value, the standard deviation and the note.

### Module plasma

- `RM_EDL_PLASMA_CRITICAL_ELECTRON_DENSITY`(frequency_hz, settings): 1/m^3, the inverse of the plasma frequency
- `RM_EDL_PLASMA_DEBYE_LENGTH`(temperature_k, electron_density_per_m3, settings): m, electrons only
- `RM_EDL_PLASMA_ELECTRON_DENSITY`(temperature_k, pressure_pa, ionization_energy_ev, partition_ratio, settings): `x/(1+x) p/(k T)` in 1/m^3. Air is a mixture and its electrons at entry come mostly from N + O -> NO+ + e, so the value is an order of magnitude for air
- `RM_EDL_PLASMA_IONIZATION_FRACTION`(temperature_k, pressure_pa, ionization_energy_ev, partition_ratio, settings): Saha fraction `x` for one kind of atom that loses one electron (no unit)
- `RM_EDL_PLASMA_IS_BLACKED_OUT`(electron_density_per_m3, frequency_hz, settings): true when the frequency is below the plasma frequency
- `RM_EDL_PLASMA_LAYER_ATTENUATION_DB`(electron_density_per_m3, frequency_hz, collision_frequency_per_s, thickness_m, settings): dB for a layer of constant density, with no reflection at the edges
- `RM_EDL_PLASMA_PLASMA_ATTENUATION_DB_PER_M`(electron_density_per_m3, frequency_hz, collision_frequency_per_s, settings): dB/m; 0 above the plasma frequency without collisions
- `RM_EDL_PLASMA_PLASMA_FREQUENCY`(electron_density_per_m3, settings): Hz
- `RM_EDL_PLASMA_CRITICAL_ELECTRON_DENSITY_U`(values, std_devs, correlation, settings): the uncertain form of `critical_electron_density`: 1/m^3, the inverse of the plasma frequency. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PLASMA_DEBYE_LENGTH_U`(values, std_devs, correlation, settings): the uncertain form of `debye_length`: m, electrons only. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PLASMA_ELECTRON_DENSITY_U`(values, std_devs, correlation, settings): the uncertain form of `electron_density`: `x/(1+x) p/(k T)` in 1/m^3. Air is a mixture and its electrons at entry come mostly from N + O -> NO+ + e, so the value is an order of magnitude for air. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PLASMA_IONIZATION_FRACTION_U`(values, std_devs, correlation, settings): the uncertain form of `ionization_fraction`: Saha fraction `x` for one kind of atom that loses one electron (no unit). It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PLASMA_LAYER_ATTENUATION_DB_U`(values, std_devs, correlation, settings): the uncertain form of `layer_attenuation_db`: dB for a layer of constant density, with no reflection at the edges. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PLASMA_PLASMA_ATTENUATION_DB_PER_M_U`(values, std_devs, correlation, settings): the uncertain form of `plasma_attenuation_db_per_m`: dB/m; 0 above the plasma frequency without collisions. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PLASMA_PLASMA_FREQUENCY_U`(values, std_devs, correlation, settings): the uncertain form of `plasma_frequency`: Hz. It gives a row of the value, the standard deviation and the note.
- `RM_EDL_PLASMA_PLASMA_REFRACTIVE_INDEX_U`(values, std_devs, correlation, settings): the uncertain form of `plasma_refractive_index`: `(re, im)` of a cold plasma without a magnetic field; the index is 1 for density 0. It gives a row of the value, the standard deviation and the note.

<!-- functions:end -->

### Not in this version

These calls have an array, a record or two results, so they have no worksheet function yet: heating_mixture_coefficient, parachute_landing_ellipse, parachute_wind_drift, parachute_within_deployment_limits and plasma_plasma_refractive_index (the plain form).
The add-in is for 64-bit Excel only. The functions do not run on several threads at the same time.

## Release notes

- 0.1.0: the first version. The plain and uncertain functions of the modules entry, heating, parachute and plasma, the settings functions, and the calls above that are not in this version.

## Technical notes

The gate runs these calls through the same code and compares the output with `example.expected`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
