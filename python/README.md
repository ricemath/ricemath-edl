# pyrmathedl

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Entry, descent and landing mathematics for Python: heating, ballistic entry, parachutes and radio
blackout. It calls the Rust library `ricemath-edl` through its C interface with `ctypes`. It has no
dependency. Every number that a paper measured is a setting with a citation, and a call can carry
an uncertainty. SI units everywhere; another unit is in the name of the argument.
The same library is also available for Ada (`ada/README.md`), Go (`go/README.md`), JavaScript (`wasm/js/README.md`) and MATLAB (`matlab/README.md`).

## Install

Build the C library and put it in the package, then install the wheel (no network needed):

```sh
cargo build --release -p ricemath-edl-capi
mkdir -p python/pyrmathedl/_lib && cp target/release/libricemath_edl_capi.so python/pyrmathedl/_lib/
python -m pip wheel --no-deps --no-build-isolation -w dist python/
python -m pip install dist/pyrmathedl-*.whl
```

The loader looks in `pyrmathedl/_lib/`, then in the file that `PYRMATHEDL_LIB` names, then in
`target/release` and `target/debug` of a checkout.

## First call

```python
import pyrmathedl as edl

print(edl.canopy_diameter(10.0, 1.5))
```

```text
2.9134624815788777
```

## The same call with an uncertainty

An argument with a standard deviation gives an `Uncertain` number (`value`, `std_dev`, `warning`).

```python
d = edl.canopy_diameter(edl.Measured(10.0, 0.5), 1.5)
print(f"{d.value:.4f} +- {d.std_dev:.4f}", d.warning)
```

```text
2.9135 +- 0.0728 None
```

## Many numbers: `_batch`

`name_batch` takes lists, `array.array` or any buffer object (a NumPy array works; NumPy is not a
dependency) and gives `array.array('d')`. A bad row raises an error with the field `index`.

```python
print(edl.canopy_diameter_batch([10.0, 20.0], [1.5, 1.5]))
```

```text
array('d', [2.9134624815788777, 4.120258154914022])
```

## Records and arrays

| Function | Inputs and result |
| --- | --- |
| `mixture_coefficient(components)` | Sequence of `(calibration_key, mass_fraction)` pairs; returns `Measured`, a float with `std_dev`. |
| `within_deployment_limits(mach, dynamic_pressure, limits)` | Mach, Pa and `DeploymentLimits(mach_min, mach_max, dynamic_pressure_min_pa, dynamic_pressure_max_pa)`; returns `LimitCheck` with four bound flags and `all`. Bounds are inclusive. |
| `wind_drift(layer_heights, descent_rates, wind_east, wind_north)` | Four equally sized sequences, in m and m/s; returns `WindDrift(east_m, north_m, time_s)`. |
| `landing_ellipse(covariance, k)` | A 2 by 2 covariance in m^2 and dimensionless scale; returns `LandingEllipse(major_m, minor_m, angle_rad, share_inside)`. |
| `is_blacked_out(electron_density, frequency, *, settings=None)` | Density in 1/m^3 and frequency in Hz; returns `bool`. `settings=` is the C `_with` form and otherwise uses the module settings. |

These calls use the C validation and raise `EdlError` for invalid inputs. Records are named tuples.
The mixture result carries the calibration uncertainty. The other calls return plain records or
a flag and have no uncertain C form. `wind_drift` checks equal lengths and `landing_ellipse`
checks the matrix shape before calling C.

## Settings

A setting is a number with a standard deviation, a unit and a citation. Order of sources: defaults,
the file that `RICEMATH_CONFIG` names, the variables `RICEMATH_EDL_*`, values that the program
sets, the argument `settings=` of one call. No folder is searched. A settings file:

```yaml
edl:
  standard_gravity: 9.8
  constants:
    speed_of_light: 3e8
```

```python
from pathlib import Path

Path("ricemath.yml").write_text("edl:\n  standard_gravity: 9.8\n  constants:\n    speed_of_light: 3e8\n")
s = edl.Settings.from_file("ricemath.yml")
s.set("vacuum_permittivity", (8.85e-12, 1e-15))
row = s.describe(as_dict=True)
for key in ("standard_gravity", "constants.speed_of_light", "vacuum_permittivity"):
    print(key, row[key]["value"], row[key]["origin"])
```

```text
standard_gravity 9.8 file ricemath.yml:2
constants.speed_of_light 300000000.0 file ricemath.yml:4
vacuum_permittivity 8.85e-12 program
```

`describe()` gives the text for a paper: each key with value, standard deviation, unit, citation and
origin (`default`, `file <path>:<line>`, `environment variable <name>`, `program`). Use
`describe(as_dict=True)` for a dictionary. `fingerprint()` is one number for the whole block.

## Read an error

Each error is a `ValueError` with `kind`, `line`, `key`, `reason` and, for a file, `file`.

```python
try:
    edl.Settings().apply_yaml("edl:\n  standard_gravity: nope\n", "bad.yml")
except edl.EdlError as error:
    print(error.kind, error.file, error.line, error.key)
```

```text
BadNumber bad.yml 2 nope
```

`SettingError` is a wrong key or value of a call; `ConfigError` is wrong file or variable text.
A failed call changes nothing.

## Functions and units

A function with a `settings=` argument reads the numbers of that `Settings`. A `calibration=` key
chooses a calibration set. A batch form exists where the last column says yes.

| Function | Units | Batch |
| --- | --- | --- |
| `ablated_mass_per_area(heat_load, effective_heat_of_ablation)` | J/m^2, J/kg; result kg/m^2 |  |
| `ballistic_coefficient(mass, drag_coefficient, area)` | mass kg, drag_coefficient 1, area m^2; result kg/m^2 |  |
| `ballistic_entry_speed(entry_speed, entry_angle, density, scale_height, ballistic_coefficient)` | m/s, rad, kg/m^3, m, kg/m^2 | yes |
| `ballistic_peak_deceleration(entry_speed, entry_angle, scale_height)` | m/s, rad, m; result m/s^2 |  |
| `ballistic_peak_deceleration_g(entry_speed, entry_angle, scale_height)` | m/s, rad, m; result g |  |
| `ballistic_peak_density(ballistic_coefficient, entry_angle, scale_height)` | kg/m^2, rad, m; result kg/m^3 |  |
| `ballistic_peak_speed(entry_speed)` | m/s |  |
| `canopy_diameter(drag_area, drag_coefficient)` | m^2, none; result m | yes |
| `convective_heat_flux(density, speed, nose_radius)` | kg/m^3, m/s, m; result W/m^2 | yes |
| `convective_heat_flux_enthalpy(stagnation_pressure, nose_radius, stagnation_enthalpy, wall_enthalpy)` | Pa, m, J/kg, J/kg; result W/m^2 |  |
| `critical_electron_density(frequency)` | Hz; result 1/m^3 |  |
| `debye_length(temperature, electron_density)` | K, 1/m^3; result m |  |
| `descent_rate(mass, gravity, density, drag_area)` | kg, m/s^2, kg/m^3, m^2; result m/s | yes |
| `drag_area_for_rate(mass, gravity, density, rate)` | kg, m/s^2, kg/m^3, m/s; result m^2 | yes |
| `electron_density(temperature, pressure, ionization_energy_ev, partition_ratio)` | K, Pa, eV, no unit; result 1/m^3 |  |
| `fay_riddell_heat_flux(rho_e, mu_e, rho_w, mu_w, h_e, h_w, h_dissociation, prandtl, lewis, velocity_gradient)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 |  |
| `filling_time(fill_constant, nominal_diameter, speed)` | none, m, m/s; result s | yes |
| `glide_range(radius, gravity, speed, ld)` | m, m/s^2, m/s, 1; result m |  |
| `glide_speed(radius, gravity, density, ballistic_coefficient, ld, bank)` | m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s |  |
| `ionization_fraction(temperature, pressure, ionization_energy_ev, partition_ratio)` | K, Pa, eV, no unit; result no unit |  |
| `layer_attenuation_db(electron_density, frequency, collision_frequency, thickness)` | 1/m^3, Hz, 1/s, m; result dB |  |
| `newtonian_velocity_gradient(nose_radius, p_e, p_inf, rho_e)` | m, Pa, Pa, kg/m^3; result 1/s |  |
| `opening_load(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor)` | Pa, m^2, none, none; result N |  |
| `opening_load_g(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor, mass)` | Pa, m^2, none, none, kg; result g |  |
| `plasma_attenuation_db_per_m(electron_density, frequency, collision_frequency)` | 1/m^3, Hz, 1/s; result dB/m | yes |
| `plasma_frequency(electron_density)` | 1/m^3; result Hz | yes |
| `plasma_refractive_index(electron_density, frequency, collision_frequency)` | 1/m^3, Hz, 1/s; result no unit |  |
| `radiative_equilibrium_temperature(heat_flux, emissivity)` | W/m^2, 1; result K |  |
| `radiative_heat_flux_venus(density, speed, nose_radius)` | kg/m^3, m/s, m; result W/m^2 |  |
| `recession_depth(heat_load, effective_heat_of_ablation, density)` | J/m^2, J/kg, kg/m^3; result m |  |
| `shock_standoff_ratio(mach, a, b)` | 1, 1, 1; result 1 |  |

The same functions are also in JavaScript (`wasm/js/`) and in Excel (`excel-xll/`).

The same library for C# is in `csharp/README.md`.

COBOL programs use the same library: see `cobol/README.md`.

## Other languages

The same functions, settings and errors are in the Excel (Office.js) package `excel/` (custom functions `RICEMATH.EDL.*`), the Python package `pyrmathedl` (`python/README.md`) and
in the Java package `com.ricemath.edl` (`java/README.md`).
The same library is also in Perl: see `perl/README.md` (`Math::RiceMath::Edl`, same function names, settings and errors).
The same library for Fortran is in `fortran/` (see `fortran/README.md`).

## Release notes

- 0.1.0 (not released): the first version. All functions with an uncertain form, `_batch` forms over lists and buffers, settings with `describe()`, and errors as exceptions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
