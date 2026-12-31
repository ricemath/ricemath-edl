# ricemath EDL for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Formulas for atmospheric entry, heating, radio blackout and parachute descent, as Excel (Office.js) custom functions.
All functions have the namespace `RICEMATH.EDL`. For example: `=RICEMATH.EDL.PARACHUTE_DESCENT_RATE(100, 9.80665, 1.225, 40)`.
The code uses the WebAssembly build of the Rust library `ricemath-edl`. This package is not published yet.

## Install from the source folder

You need Node 22 or later and TypeScript 5.9 or later.

1. Build the WebAssembly file: `sh wasm/build.sh`.
2. Check the types: `cd excel && tsc -p tsconfig.json`.
3. Load `generated/manifest.xml` in Excel as a test add-in. `generated/functions.json` describes the functions.
4. In your add-in code, call `await init(bytes)` with the bytes of the `.wasm` file, then `register()`.

## How to call a function

- Give numbers or cells. Give a range to get a range: all ranges must have the same size, and a single number is used for each cell.
- A function with the ending `_U` takes the inputs, then one standard deviation for each input. It gives one row: value, std_dev and note.
  The note is empty, or it says `near_limit` or `outside_calibration` with the name of the input.
- A function with the ending `_PROPAGATE` takes the inputs, the standard deviations, and an optional square range of correlations.
  It gives one row: value, std_dev, note, then the gradient (one number for each input).
- A function that uses a constant of a paper takes an optional last argument `settings`: a set key (for example `sutton_graves_mars`)
  or the text of settings in YAML format.

## Example

This code gives the output below.

```ts
import { readFileSync } from 'node:fs';
import { init, FUNCTIONS, ExcelError } from './src/index.ts';

await init(readFileSync(process.argv[2]!));
const f = FUNCTIONS;
console.log(`descent rate ${(f['PARACHUTE_DESCENT_RATE']!(100, 9.80665, 1.225, 40) as number).toFixed(4)} m/s`);
const row = f['PARACHUTE_DESCENT_RATE_U']!(100, 9.80665, 1.225, 40, 1, 0, 0, 0) as number[][];
console.log(`with uncertainty ${row[0]![0]!.toFixed(4)} +- ${row[0]![1]!.toFixed(4)} m/s`);
try {
  f['PARACHUTE_DESCENT_RATE']!(-1, 9.80665, 1.225, 40);
} catch (e) {
  if (e instanceof ExcelError) console.log(`error ${e.code}: ${e.message}`);
}
```

Output:

```
descent rate 6.3267 m/s
with uncertainty 6.3267 +- 0.0316 m/s
error #NUM!: mass: argument is outside its range
```

## How to read an error

An error gives `#NUM!` when an input is outside its range, or is not finite, or a standard deviation or a correlation is not valid.
All other errors give `#VALUE!`: an input that is not a number, an unknown set key, a wrong range size, bad settings text.
The message starts with the name of the argument, for example `mass: argument is outside its range`.
In the code of the package, an error is an `ExcelError` with `code` and `message`.

## How to give an uncertainty

Use the `_U` function and give a standard deviation for each input (0 for an exact input).
`=RICEMATH.EDL.PARACHUTE_DESCENT_RATE_U(100, 9.80665, 1.225, 40, 1, 0, 0, 0)` gives 6.3267, 0.0316 and an empty note.
The standard deviation of the result follows the rules of `spec/uncertainty.md`. Inputs are independent, unless you give
a correlation to the `_PROPAGATE` function.

## Settings

The default settings are in the library. These functions change them for the whole workbook session:

| Function | What it does |
|---|---|
| `SETTINGS_DEFAULTS()` | goes back to the built-in defaults |
| `SETTINGS_FROM_YAML(text)` | applies the text of a `.yml` file; gives the number of lines applied |
| `SETTINGS_FROM_ENV(text)` | applies lines `RICEMATH_EDL_NAME=value`; gives the number of lines applied |
| `SETTINGS_SET(key, value, std_dev)` | sets one number, with an optional standard deviation |
| `SETTINGS_SET_FRACTION(key, numerator, denominator)` | sets one number as an exact fraction; resets its standard deviation to zero |
| `SETTINGS_VALIDATE()` | validates the current settings through the core parser; gives true on success |
| `SETTINGS_YAML()` | gives the settings as text in YAML format |
| `SETTINGS_DESCRIBE()` | gives a table: key, value, std_dev and origin (`default`, `text`, `program` or the file or variable) |

In Node code you also have `settingsFromFile(path)` (a `.yml` or `.env` file) and `settingsFromEnvironment(process.env)`
(the variables `RICEMATH_EDL_*`). The parser is the one of the C library. See `docs/pages/settings.md` for the keys.

## Functions

Each function has the plain form, and the forms `_U` and `_PROPAGATE` where they are listed. Units are SI.
The C `_batch` calls use the corresponding plain worksheet function with range inputs; a scalar input is broadcast to every cell.
The C `_with` calls use the corresponding plain function with its optional final `settings` argument.
The exported `Settings` class provides `new Settings()`, `applyYaml(text)`, `get(key)`, `setNamed(key, setKey)` and
`fingerprint()` (a BigInt in JavaScript). Dispose each instance when finished.
The WebAssembly JavaScript bridge cannot marshal the structured calls `heating_mixture_coefficient`,
`parachute_wind_drift`, `parachute_landing_ellipse` and `parachute_within_deployment_limits`, or the C setting-info catalogue. The refractive-index `_with` call also needs two output buffers, which the scalar bridge cannot supply.
[Language coverage](../docs/language-coverage.md) gives the reason for each excluded call and the names of the existing calls.

### entry

| Function | Inputs | Result |
|---|---|---|
| `ENTRY_BALLISTIC_COEFFICIENT`, `ENTRY_BALLISTIC_COEFFICIENT_U`, `ENTRY_BALLISTIC_COEFFICIENT_PROPAGATE` | mass, drag_coefficient, area | `m / (Cd A)` in kg/m^2 |
| `ENTRY_BALLISTIC_ENTRY_SPEED`, `ENTRY_BALLISTIC_ENTRY_SPEED_U`, `ENTRY_BALLISTIC_ENTRY_SPEED_PROPAGATE` | entry_speed, entry_angle, density, scale_height, ballistic_coefficient | speed on a straight path, `V_E exp(rho H / (2 beta sin g_E))` |
| `ENTRY_BALLISTIC_PEAK_DECELERATION`, `ENTRY_BALLISTIC_PEAK_DECELERATION_U`, `ENTRY_BALLISTIC_PEAK_DECELERATION_PROPAGATE` | entry_speed, entry_angle, scale_height | `-V_E^2 sin g_E / (2 e H)` in m/s^2; `ballistic_peak_deceleration_g` in g (setting `standard_gravity`) |
| `ENTRY_BALLISTIC_PEAK_DECELERATION_G`, `ENTRY_BALLISTIC_PEAK_DECELERATION_G_U`, `ENTRY_BALLISTIC_PEAK_DECELERATION_G_PROPAGATE` | entry_speed, entry_angle, scale_height, settings (optional) | `entry::ballistic_peak_deceleration_g_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. |
| `ENTRY_BALLISTIC_PEAK_DENSITY`, `ENTRY_BALLISTIC_PEAK_DENSITY_U`, `ENTRY_BALLISTIC_PEAK_DENSITY_PROPAGATE` | ballistic_coefficient, entry_angle, scale_height | `entry::ballistic_peak_density_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. |
| `ENTRY_BALLISTIC_PEAK_SPEED`, `ENTRY_BALLISTIC_PEAK_SPEED_U`, `ENTRY_BALLISTIC_PEAK_SPEED_PROPAGATE` | entry_speed | `entry::ballistic_peak_speed_u`: `inputs` has 1 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. |
| `ENTRY_GLIDE_RANGE`, `ENTRY_GLIDE_RANGE_U`, `ENTRY_GLIDE_RANGE_PROPAGATE` | radius, gravity, speed, ld | `entry::glide_range_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. |
| `ENTRY_GLIDE_SPEED`, `ENTRY_GLIDE_SPEED_U`, `ENTRY_GLIDE_SPEED_PROPAGATE` | radius, gravity, density, ballistic_coefficient, ld, bank | `entry::glide_speed_u`: `inputs` has 6 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. |

### heating

| Function | Inputs | Result |
|---|---|---|
| `HEATING_ABLATED_MASS_PER_AREA`, `HEATING_ABLATED_MASS_PER_AREA_U`, `HEATING_ABLATED_MASS_PER_AREA_PROPAGATE` | heat_load, effective_heat_of_ablation | Ablated mass per area in kg/m^2, `Q/q*`. |
| `HEATING_CONVECTIVE_HEAT_FLUX`, `HEATING_CONVECTIVE_HEAT_FLUX_U`, `HEATING_CONVECTIVE_HEAT_FLUX_PROPAGATE` | density, speed, nose_radius, settings (optional) | `k sqrt(rho/R_n) V^3` in W/m^2. Sets: `sutton_graves_mars` and `tr_r376_air`, `_n2`, `_o2`, `_h2`, `_he`, `_ne`, `_ar`, `_co2`, `_nh3`, `_ch4` |
| `HEATING_CONVECTIVE_HEAT_FLUX_ENTHALPY`, `HEATING_CONVECTIVE_HEAT_FLUX_ENTHALPY_U`, `HEATING_CONVECTIVE_HEAT_FLUX_ENTHALPY_PROPAGATE` | stagnation_pressure, nose_radius, stagnation_enthalpy, wall_enthalpy, settings (optional) | the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`; `k = K / (2 sqrt(101325))` follows with `p_s = rho V^2`, `h_s = V^2/2`, `h_w = 0` (an approximation) |
| `HEATING_FAY_RIDDELL_HEAT_FLUX`, `HEATING_FAY_RIDDELL_HEAT_FLUX_U`, `HEATING_FAY_RIDDELL_HEAT_FLUX_PROPAGATE` | rho_e, mu_e, rho_w, mu_w, h_e, h_w, h_dissociation, prandtl, lewis, velocity_gradient, settings (optional) | Fay and Riddell 1958; `_with(&FAY_RIDDELL_1958, ...)` takes the set |
| `HEATING_NEWTONIAN_VELOCITY_GRADIENT`, `HEATING_NEWTONIAN_VELOCITY_GRADIENT_U`, `HEATING_NEWTONIAN_VELOCITY_GRADIENT_PROPAGATE` | nose_radius, p_e, p_inf, rho_e | `(1/R_n) sqrt(2 (p_e - p_inf)/rho_e)` in 1/s |
| `HEATING_RADIATIVE_EQUILIBRIUM_TEMPERATURE`, `HEATING_RADIATIVE_EQUILIBRIUM_TEMPERATURE_U`, `HEATING_RADIATIVE_EQUILIBRIUM_TEMPERATURE_PROPAGATE` | heat_flux, emissivity, settings (optional) | `(q/(eps sigma))^(1/4)` in K (setting `constants.stefan_boltzmann_constant`) |
| `HEATING_RADIATIVE_HEAT_FLUX_VENUS`, `HEATING_RADIATIVE_HEAT_FLUX_VENUS_U`, `HEATING_RADIATIVE_HEAT_FLUX_VENUS_PROPAGATE` | density, speed, nose_radius, settings (optional) | `a V^b rho^1.2 R_n^0.49`, two speed ranges; error outside 12000 m/s and nose radius 0.20 to 0.75 m. The two parts do not meet exactly at 10028 m/s (the step is about 0.02 %) |
| `HEATING_RECESSION_DEPTH`, `HEATING_RECESSION_DEPTH_U`, `HEATING_RECESSION_DEPTH_PROPAGATE` | heat_load, effective_heat_of_ablation, density | Recession depth in m, `Q/(q* rho)`. |
| `HEATING_SHOCK_STANDOFF_RATIO`, `HEATING_SHOCK_STANDOFF_RATIO_U`, `HEATING_SHOCK_STANDOFF_RATIO_PROPAGATE` | mach, a, b | `a exp(b/M^2)`, Mach above 1; `a` and `b` have no default |

### plasma

| Function | Inputs | Result |
|---|---|---|
| `PLASMA_CRITICAL_ELECTRON_DENSITY`, `PLASMA_CRITICAL_ELECTRON_DENSITY_U`, `PLASMA_CRITICAL_ELECTRON_DENSITY_PROPAGATE` | frequency, settings (optional) | 1/m^3, the inverse of the plasma frequency |
| `PLASMA_DEBYE_LENGTH`, `PLASMA_DEBYE_LENGTH_U`, `PLASMA_DEBYE_LENGTH_PROPAGATE` | temperature, electron_density, settings (optional) | m, electrons only |
| `PLASMA_ELECTRON_DENSITY`, `PLASMA_ELECTRON_DENSITY_U`, `PLASMA_ELECTRON_DENSITY_PROPAGATE` | temperature, pressure, ionization_energy_ev, partition_ratio, settings (optional) | `x/(1+x) p/(k T)` in 1/m^3. Air is a mixture and its electrons at entry come mostly from N + O -> NO+ + e, so the value is an order of magnitude for air |
| `PLASMA_IONIZATION_FRACTION`, `PLASMA_IONIZATION_FRACTION_U`, `PLASMA_IONIZATION_FRACTION_PROPAGATE` | temperature, pressure, ionization_energy_ev, partition_ratio, settings (optional) | Saha fraction `x` for one kind of atom that loses one electron (no unit) |
| `PLASMA_IS_BLACKED_OUT` | electron_density, frequency, settings (optional) | true when the frequency is below the plasma frequency |
| `PLASMA_LAYER_ATTENUATION_DB`, `PLASMA_LAYER_ATTENUATION_DB_U`, `PLASMA_LAYER_ATTENUATION_DB_PROPAGATE` | electron_density, frequency, collision_frequency, thickness, settings (optional) | dB for a layer of constant density, with no reflection at the edges |
| `PLASMA_PLASMA_ATTENUATION_DB_PER_M`, `PLASMA_PLASMA_ATTENUATION_DB_PER_M_U`, `PLASMA_PLASMA_ATTENUATION_DB_PER_M_PROPAGATE` | electron_density, frequency, collision_frequency, settings (optional) | dB/m; 0 above the plasma frequency without collisions |
| `PLASMA_PLASMA_FREQUENCY`, `PLASMA_PLASMA_FREQUENCY_U`, `PLASMA_PLASMA_FREQUENCY_PROPAGATE` | electron_density, settings (optional) | Hz |
| `PLASMA_PLASMA_REFRACTIVE_INDEX`, `PLASMA_PLASMA_REFRACTIVE_INDEX_U`, `PLASMA_PLASMA_REFRACTIVE_INDEX_PROPAGATE` | electron_density, frequency, collision_frequency, settings (optional) | `(re, im)` of a cold plasma without a magnetic field; the index is 1 for density 0 |

### parachute

| Function | Inputs | Result |
|---|---|---|
| `PARACHUTE_CANOPY_DIAMETER`, `PARACHUTE_CANOPY_DIAMETER_U`, `PARACHUTE_CANOPY_DIAMETER_PROPAGATE` | drag_area, drag_coefficient | `sqrt(4 CdS / (pi Cd))` in m |
| `PARACHUTE_DESCENT_RATE`, `PARACHUTE_DESCENT_RATE_U`, `PARACHUTE_DESCENT_RATE_PROPAGATE` | mass, gravity, density, drag_area | `sqrt(2 m g / (rho CdS))` in m/s |
| `PARACHUTE_DRAG_AREA_FOR_RATE`, `PARACHUTE_DRAG_AREA_FOR_RATE_U`, `PARACHUTE_DRAG_AREA_FOR_RATE_PROPAGATE` | mass, gravity, density, rate | `2 m g / (rho v^2)` in m^2 |
| `PARACHUTE_FILLING_TIME`, `PARACHUTE_FILLING_TIME_U`, `PARACHUTE_FILLING_TIME_PROPAGATE` | fill_constant, nominal_diameter, speed | `n D_0 / V` in s. The fill constant `n` depends on the canopy and has no default: take it from the data of the maker, from drop tests or from a handbook (Knacke, NWC TP 6575) |
| `PARACHUTE_OPENING_LOAD`, `PARACHUTE_OPENING_LOAD_U`, `PARACHUTE_OPENING_LOAD_PROPAGATE` | dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor | `q CdS C_x X_1` in N. `C_x` and `X_1` have no default; `X_1` is above 0 and at most 1 |
| `PARACHUTE_OPENING_LOAD_G`, `PARACHUTE_OPENING_LOAD_G_U`, `PARACHUTE_OPENING_LOAD_G_PROPAGATE` | dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor, mass, settings (optional) | Opening load as a multiple of standard gravity. |

## Release notes

- 0.1.0: first version. Custom functions for the four modules, the forms `_U` and `_PROPAGATE`, and the settings functions.

## Licence

MIT OR Apache-2.0.

## Technical notes

The gate runs this code and compares the output with `example.expected`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
