# ricemathedl: entry, heating, radio blackout and descent formulas for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Short formulas for a first estimate of a capsule, a probe, a balloon or a sounding rocket. Units are SI
(m, kg, s, rad, Pa, W/m^2, K, 1/m^3). A flight path angle is negative below the horizon. The mathematics is in the
C library of ricemath-edl; this package calls it and reads the settings.

## Install

Build the C library, then install the package. The two variables name the header folder and the library file.

```text
cargo build --release -p ricemath-edl-capi
EDL_CAPI_INCLUDE=$PWD/capi/include EDL_CAPI_LIB=$PWD/target/release/libricemath_edl_capi.a R CMD INSTALL r
```

## A call

Each function takes numeric vectors (a length 1 argument is repeated) and gives a numeric vector.

```r
library(ricemathedl)
ballistic_coefficient(100, 0.3, 2)
descent_rate(c(80, 100), 9.80665, 1.225, 40)
```

```text
[1] 166.6667
[1] 5.658773 6.326701
```

## Uncertain results

`std_dev` is a named list (or one number for each argument, in order). The result has `value`, `std_dev`
and `warning`.

```r
r <- canopy_diameter(40, 0.8, std_dev = list(drag_area = 1, drag_coefficient = 0.02))
r
r$std_dev > 0
```

```text
[1] 7.978846 +- 0.1410474
[1] TRUE
```

## Settings

`settings()` gives the default settings: the built-in defaults, then the file that `RICEMATH_CONFIG` names, then the
variables `RICEMATH_EDL_*`; they are read when the package is loaded, and no other file is read. A settings object is
never changed in place. Use `settings_set()`, `settings_from_file()`, `settings_from_env()`,
`settings_from_env_text()`, `set_default_settings()`, `settings_yaml()` and `describe_settings()`.

```r
s <- settings_set(settings(builtin = TRUE), "vacuum_permittivity", 9e-12)
debye_length(6000, 1e18) == debye_length(6000, 1e18, settings = settings(builtin = TRUE))
debye_length(6000, 1e18) == debye_length(6000, 1e18, settings = s)
d <- describe_settings(s)
d[d$key == "vacuum_permittivity", c("key", "origin")]
```

```text
[1] TRUE
[1] FALSE
                   key  origin
20 vacuum_permittivity program
```

## Errors

An error is a condition of class `ricemath_edl_error` with `kind`, `argument` and `reason`.

```r
e <- tryCatch(canopy_diameter(NaN, 0.8), error = function(e) e)
class(e)
e$kind
```

```text
[1] "ricemath_edl_error" "error"              "condition"         
[1] "OutOfRange"
```

## Functions

Entry: `ballistic_coefficient()`, `ballistic_entry_speed()`, `ballistic_peak_deceleration_g()`, `ballistic_peak_deceleration()`, `ballistic_peak_density()`, `ballistic_peak_speed()`, `glide_range()`, `glide_speed()`

Heating: `ablated_mass_per_area()`, `convective_heat_flux_enthalpy()`, `convective_heat_flux()`, `fay_riddell_heat_flux()`, `newtonian_velocity_gradient()`, `radiative_equilibrium_temperature()`, `radiative_heat_flux_venus()`, `recession_depth()`, `shock_standoff_ratio()`

Plasma: `critical_electron_density()`, `debye_length()`, `electron_density()`, `ionization_fraction()`, `layer_attenuation_db()`, `plasma_attenuation_db_per_m()`, `plasma_frequency()`, `plasma_refractive_index()`

Parachute: `canopy_diameter()`, `descent_rate()`, `drag_area_for_rate()`, `filling_time()`, `opening_load_g()`, `opening_load()`

The arguments are in the usage of `?ricemath_edl_functions`. A function with a calibration takes `calibration =` (the key of a set).

## Release notes

- 0.1.0 (not released): the first version. 31 functions with vectors, settings, calibration sets and uncertain results, and errors of class `ricemath_edl_error`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
