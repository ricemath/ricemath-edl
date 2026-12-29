# ricemath-edl for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Entry, descent and landing mathematics for COBOL: heating, ballistic entry, parachutes and radio
blackout. A COBOL program calls the C functions of the library directly with `CALL "rm_edl_..."`
(GnuCOBOL, `cobc -x -fstatic-call`). The folder has the copybooks, the tests and one example. Every
number that a paper measured is a setting with a citation, and a call can carry an uncertainty. SI units
everywhere; another unit is in the name of the argument.

## Install

You need GnuCOBOL 3.2 or newer (`cobc`), a C compiler and the Rust tool chain. Work in the source
folder of the library. No network is needed.

```sh
cargo build --release -p ricemath-edl-capi
cobc -x -free -fstatic-call -Wall -I cobol/copy -o my-program my-program.cob \
    target/release/libricemath_edl_capi.a -lm -ldl -lpthread
```

`-I cobol/copy` finds the copybooks. Put `COPY RMEDL-ARGS.` in `WORKING-STORAGE SECTION`. It
brings the status codes (`RM-EDL-OK` and the others), one group for each C structure
(`RM-MEASURED`, `RM-UNCERTAIN`, `RM-DETAIL`, `RM-SETTING-INFO`, and more) and the work
areas of the examples. Use free format (`>>SOURCE FORMAT FREE`).

## First call

Give a number to a C function `BY VALUE` as `COMP-2`. Give a result `BY REFERENCE`. The function
returns a status: 0 is success. Texts are a pointer and a length, with no NUL at the end.

```cobol
>>SOURCE FORMAT FREE
*> Canopy diameter: a plain call, a call with an uncertainty, and an error.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMEDL-ARGS.
01 DRAG-AREA COMP-2 VALUE 10.0.
01 DRAG-COEFFICIENT COMP-2 VALUE 1.5.
01 DIAMETER COMP-2.
01 SHOW PIC -9(4).9(6).
01 SHOW-CODE PIC 9(3).
PROCEDURE DIVISION.
MAIN-PARA.
    CALL "rm_edl_parachute_canopy_diameter" USING BY VALUE DRAG-AREA
        BY VALUE DRAG-COEFFICIENT BY REFERENCE DIAMETER RM-DETAIL
        RETURNING WS-ST
    MOVE DIAMETER TO SHOW
    DISPLAY "diameter (m): " SHOW
    *> The same call with a standard deviation: 10.0 m2 plus or minus 0.5 m2.
    MOVE 10.0 TO WS-INP-V(1)
    MOVE 0.5 TO WS-INP-S(1)
    MOVE 1.5 TO WS-INP-V(2)
    MOVE 0.0 TO WS-INP-S(2)
    CALL "rm_edl_parachute_canopy_diameter_u" USING BY REFERENCE WS-INP
        BY REFERENCE RM-UNCERTAIN RM-DETAIL RETURNING WS-ST
    MOVE RM-UNCERTAIN-VALUE TO SHOW
    DISPLAY "diameter (m): " SHOW
    MOVE RM-UNCERTAIN-STD-DEV TO SHOW
    DISPLAY "standard deviation (m): " SHOW
    *> A drag area below 0 is an error: the status is not 0 and the result is not changed.
    MOVE -1.0 TO DRAG-AREA
    CALL "rm_edl_parachute_canopy_diameter" USING BY VALUE DRAG-AREA
        BY VALUE DRAG-COEFFICIENT BY REFERENCE DIAMETER RM-DETAIL
        RETURNING WS-ST
    MOVE WS-ST TO SHOW-CODE
    DISPLAY "status: " SHOW-CODE
    STOP RUN.
```

The program prints:

```text
diameter (m):  0002.913462
diameter (m):  0002.913462
standard deviation (m):  0000.072836
status: 010
```

## The same call with an uncertainty

A function with a `_u` form takes a table of `inputs`: for each input a value and a standard deviation
(`WS-INP-V(n)` and `WS-INP-S(n)`), in the order of the plain call. The result is `RM-UNCERTAIN`
with `RM-UNCERTAIN-VALUE`, `RM-UNCERTAIN-STD-DEV` and a warning (`RM-UNCERTAIN-WARNING-KIND`). The
rules are in spec/uncertainty.md. A standard deviation below 0 gives `RM-EDL-BAD-STD-DEV`. The form
`_propagate` takes the values, the standard deviations and a correlation (an N by N table
row by row, or `BY VALUE WS-NULLP` for none) and also gives the gradient. A bad correlation gives
`RM-EDL-BAD-CORRELATION`. In the entry module the C library has only these forms.

## Settings

A setting is a number with a standard deviation, a unit and a citation. A function that uses a
constant of a paper has a form `_with` that takes the settings block as the first argument (or after
it, `_u` and `_propagate`). The block is `rm_edl_settings_size()` bytes. Make it with
`rm_edl_settings_default`. The same calls as in the Python package:

| What you want | Call |
| --- | --- |
| The defaults | `rm_edl_settings_default` |
| Settings from a file | read the file into a text, then `rm_edl_settings_apply_yaml` |
| Settings from the variables `RICEMATH_EDL_*` | `ACCEPT ... FROM ENVIRONMENT` and `rm_edl_settings_apply_env_var`, or `rm_edl_settings_apply_env_text` for a text |
| Set one number | `rm_edl_settings_set` (value and standard deviation), `rm_edl_settings_set_fraction`, `rm_edl_settings_set_named` |
| Read one number | `rm_edl_settings_get` |
| Write as YAML | `rm_edl_settings_yaml` (buffer, size, and the size that is needed) |
| Describe | `rm_edl_settings_info_count` and `rm_edl_settings_info` give key, unit, citation and locator of each setting; `rm_edl_settings_fingerprint` is one number for the block |
| Check | `rm_edl_settings_validate` |

A settings file:

```yaml
edl:
  constants.speed_of_light: 3e8
```

The key of a number is `constants.speed_of_light`; the key `constants.speed_of_light_sd` is its
standard deviation. A failed call changes nothing. The same cases as in the other languages are in
spec/config_cases.tsv; the test cobol/tests/settings.cob runs all of them.

## Read an error

Each function returns a status. 0 is `RM-EDL-OK`. Other values: `RM-EDL-NULL-POINTER` (1),
`RM-EDL-BAD-ARGUMENT` (3), `RM-EDL-LENGTH-MISMATCH` (4), `RM-EDL-OUT-OF-RANGE` (10),
`RM-EDL-NOT-FINITE` (11), `RM-EDL-BAD-SETTING` (12), `RM-EDL-BAD-STD-DEV` (20),
`RM-EDL-BAD-CORRELATION` (21), `RM-EDL-UNAVAILABLE` (22) and the text errors 30 to 39
(`RM-EDL-CONFIG-UNKNOWN-KEY`, and more). The last argument of each call is `RM-DETAIL`: it has the
kind, the name of the argument (`RM-DETAIL-ARGUMENT` and its length), the reason, and for a text the line
(first line is 1) and the byte range. After an error the results are not changed.

## Functions and units

Each input is a `COMP-2` given `BY VALUE`. A name that ends in `_pa`, `_m`, `_k` or `_per_m3` has its
unit in the name; SI units everywhere. A flight path angle is negative below the horizon. A function
with `set_key` takes a text (pointer and length) that chooses a calibration set, for example
`sutton_graves_mars`. A function with `_batch` takes arrays and a length. For more detail see
docs/pages/functions.md.

### Module entry

- `CALL "rm_edl_entry_ballistic_coefficient_u"`
  - Inputs (in this order, SI units): `mass`, `drag_coefficient`, `area`
  - Result: `RM-UNCERTAIN` (value, standard deviation, warning); give the inputs as `RM-MEASURED` entries. `m / (Cd A)` in kg/m^2
- `CALL "rm_edl_entry_ballistic_entry_speed_u"`
  - Inputs (in this order, SI units): `entry_speed`, `entry_angle`, `density`, `scale_height`, `ballistic_coefficient`
  - Result: `RM-UNCERTAIN` (value, standard deviation, warning); give the inputs as `RM-MEASURED` entries. speed on a straight path, `V_E exp(rho H / (2 beta sin g_E))`
- `CALL "rm_edl_entry_ballistic_peak_deceleration_u"`
  - Inputs (in this order, SI units): `entry_speed`, `entry_angle`, `scale_height`
  - Result: `RM-UNCERTAIN` (value, standard deviation, warning); give the inputs as `RM-MEASURED` entries. `-V_E^2 sin g_E / (2 e H)` in m/s^2; `ballistic_peak_deceleration_g` in g (setting `standard_gravity`)
- `CALL "rm_edl_entry_ballistic_peak_deceleration_g_u"`
  - Result: `RM-UNCERTAIN` (value, standard deviation, warning); give the inputs as `RM-MEASURED` entries. Entry function; the formula and the inputs are in docs/pages/functions.md.
- `CALL "rm_edl_entry_ballistic_peak_density_u"`
  - Result: `RM-UNCERTAIN` (value, standard deviation, warning); give the inputs as `RM-MEASURED` entries. Entry function; the formula and the inputs are in docs/pages/functions.md.
- `CALL "rm_edl_entry_ballistic_peak_speed_u"`
  - Result: `RM-UNCERTAIN` (value, standard deviation, warning); give the inputs as `RM-MEASURED` entries. Entry function; the formula and the inputs are in docs/pages/functions.md.
- `CALL "rm_edl_entry_glide_speed_u"`
  - Result: `RM-UNCERTAIN` (value, standard deviation, warning); give the inputs as `RM-MEASURED` entries. Entry function; the formula and the inputs are in docs/pages/functions.md.
- `CALL "rm_edl_entry_glide_range_u"`
  - Result: `RM-UNCERTAIN` (value, standard deviation, warning); give the inputs as `RM-MEASURED` entries. Entry function; the formula and the inputs are in docs/pages/functions.md.

### Module heating

- `CALL "rm_edl_heating_convective_heat_flux"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `density_kg_per_m3`, `speed_m_per_s`, `nose_radius_m`
  - Result (BY REFERENCE): `out_w_per_m2`
  - Stagnation-point convective heat flux in W/m^2, `k sqrt(rho/R_n) V^3`. `set_key` is a key such as `sutton_graves_mars` or `tr_r376_air`.
- `CALL "rm_edl_heating_convective_heat_flux_enthalpy"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `stagnation_pressure_pa`, `nose_radius_m`, `stagnation_enthalpy_j_per_kg`, `wall_enthalpy_j_per_kg`
  - Result (BY REFERENCE): `out_w_per_m2`
  - Convective heat flux in W/m^2 of the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`.
- `CALL "rm_edl_heating_mixture_coefficient"`
  - The coefficient `K` of a gas mixture: `count` base gases, each with a set key (pointer in `keys`, length in `key_lens`) and a mass fraction in `mass_fractions`.
- `CALL "rm_edl_heating_newtonian_velocity_gradient"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `nose_radius_m`, `edge_pressure_pa`, `free_stream_pressure_pa`, `edge_density_kg_per_m3`
  - Result (BY REFERENCE): `out_per_s`
  - Newtonian velocity gradient at the stagnation point in 1/s.
- `CALL "rm_edl_heating_fay_riddell_heat_flux"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `rho_e_kg_per_m3`, `mu_e_pa_s`, `rho_w_kg_per_m3`, `mu_w_pa_s`, `h_e_j_per_kg`, `h_w_j_per_kg`, `h_dissociation_j_per_kg`, `prandtl`, `lewis`, `velocity_gradient_per_s`
  - Result (BY REFERENCE): `out_w_per_m2`
  - Fay and Riddell heat flux in W/m^2 with the set `fay_riddell_1958`.
- `CALL "rm_edl_heating_radiative_heat_flux_venus"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `density_kg_per_m3`, `speed_m_per_s`, `nose_radius_m`
  - Result (BY REFERENCE): `out_w_per_m2`
  - Radiative heat flux for Venus entry in W/m^2 (speed up to 12000 m/s, nose radius 0.20 to 0.75 m).
- `CALL "rm_edl_heating_radiative_equilibrium_temperature"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `heat_flux_w_per_m2`, `emissivity`
  - Result (BY REFERENCE): `out_k`
  - Radiative equilibrium wall temperature in K with the default settings.
- `CALL "rm_edl_heating_ablated_mass_per_area"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `heat_load_j_per_m2`, `effective_heat_of_ablation_j_per_kg`
  - Result (BY REFERENCE): `out_kg_per_m2`
  - Ablated mass per area in kg/m^2, `Q/q*`.
- `CALL "rm_edl_heating_recession_depth"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `heat_load_j_per_m2`, `effective_heat_of_ablation_j_per_kg`, `density_kg_per_m3`
  - Result (BY REFERENCE): `out_m`
  - Recession depth in m, `Q/(q* rho)`.
- `CALL "rm_edl_heating_shock_standoff_ratio"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `mach`, `a`, `b`
  - Result (BY REFERENCE): `out_ratio`
  - Shock standoff ratio `a exp(b/M^2)` for a Mach number above 1; `a` and `b` have no default.

### Module parachute

- `CALL "rm_edl_parachute_descent_rate"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `mass_kg`, `gravity_m_per_s2`, `density_kg_per_m3`, `drag_area_m2`
  - Result (BY REFERENCE): `out_m_per_s`
  - Steady descent rate in m/s.
- `CALL "rm_edl_parachute_drag_area_for_rate"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `mass_kg`, `gravity_m_per_s2`, `density_kg_per_m3`, `rate_m_per_s`
  - Result (BY REFERENCE): `out_m2`
  - Drag area in m^2 for a steady descent rate.
- `CALL "rm_edl_parachute_canopy_diameter"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `drag_area_m2`, `drag_coefficient`
  - Result (BY REFERENCE): `out_m`
  - Nominal canopy diameter in m.
- `CALL "rm_edl_parachute_filling_time"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `fill_constant`, `nominal_diameter_m`, `speed_m_per_s`
  - Result (BY REFERENCE): `out_s`
  - Filling time in s.
- `CALL "rm_edl_parachute_opening_load"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `dynamic_pressure_pa`, `drag_area_m2`, `opening_load_factor`, `load_reduction_factor`
  - Result (BY REFERENCE): `out_n`
  - Opening load in N.
- `CALL "rm_edl_parachute_opening_load_g"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `dynamic_pressure_pa`, `drag_area_m2`, `opening_load_factor`, `load_reduction_factor`, `mass_kg`
  - Result (BY REFERENCE): `out_g`
  - Opening load as a multiple of standard gravity.
- `CALL "rm_edl_parachute_within_deployment_limits"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `mach`, `dynamic_pressure_pa`
  - Checks a Mach number and a dynamic pressure against the limits of the caller.
- `CALL "rm_edl_parachute_wind_drift"`
  - Drift over `count` layers: heights in m, descent rates in m/s, wind east and north in m/s (four arrays of `count` doubles).
- `CALL "rm_edl_parachute_landing_ellipse"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `k`
  - Ellipse of `k` standard deviations of a 2 by 2 covariance in m^2: `covariance_m2` has 4 doubles, row by row.

### Module plasma

- `CALL "rm_edl_plasma_ionization_fraction"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `temperature_k`, `pressure_pa`, `ionization_energy_ev`, `partition_ratio`
  - Result (BY REFERENCE): `out_fraction`
  - Saha ionization fraction in (0, 1) of one kind of atom.
- `CALL "rm_edl_plasma_electron_density"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `temperature_k`, `pressure_pa`, `ionization_energy_ev`, `partition_ratio`
  - Result (BY REFERENCE): `out_per_m3`
  - Electron density in 1/m^3 from the Saha equation.
- `CALL "rm_edl_plasma_plasma_frequency"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `electron_density_per_m3`
  - Result (BY REFERENCE): `out_hz`
  - Plasma frequency in Hz.
- `CALL "rm_edl_plasma_critical_electron_density"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `frequency_hz`
  - Result (BY REFERENCE): `out_per_m3`
  - Electron density in 1/m^3 at which the plasma frequency equals `frequency_hz`.
- `CALL "rm_edl_plasma_debye_length"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `temperature_k`, `electron_density_per_m3`
  - Result (BY REFERENCE): `out_m`
  - Debye length in m.
- `CALL "rm_edl_plasma_plasma_attenuation_db_per_m"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `electron_density_per_m3`, `frequency_hz`, `collision_frequency_per_s`
  - Result (BY REFERENCE): `out_db_per_m`
  - Attenuation of a wave in a plasma in dB/m.
- `CALL "rm_edl_plasma_layer_attenuation_db"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `electron_density_per_m3`, `frequency_hz`, `collision_frequency_per_s`, `thickness_m`
  - Result (BY REFERENCE): `out_db`
  - Attenuation in dB of a layer of constant density.
- `CALL "rm_edl_plasma_plasma_refractive_index"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `electron_density_per_m3`, `frequency_hz`, `collision_frequency_per_s`
  - Result (BY REFERENCE): `out_re`, `out_im`
  - Refractive index of a cold plasma: real part to `out_re`, imaginary part (at most 0) to `out_im`.
- `CALL "rm_edl_plasma_is_blacked_out"`
  - Inputs (BY VALUE, COMP-2, in this order, SI units, unit in the name): `electron_density_per_m3`, `frequency_hz`
  - Result (BY REFERENCE): `out_flag`
  - Writes 1 to `out_flag` when the frequency is below the plasma frequency (blackout), else 0.

### Functions with structures and lists

`rm_edl_heating_mixture_coefficient` takes a table of key pointers, a table of key lengths and a
table of mass fractions; `rm_edl_parachute_within_deployment_limits` takes the group `RM-DEPLOYMENT-LIMITS`
and gives `RM-LIMIT-CHECK` (1 when that limit is passed); `rm_edl_parachute_wind_drift` takes four tables of
layers and gives `RM-WIND-DRIFT`; `rm_edl_parachute_landing_ellipse` takes a 2 by 2 covariance (4 numbers) and
`k`, and gives `RM-LANDING-ELLIPSE`.

## Release notes

- First version: the C functions of the four modules (entry, heating, parachute, plasma), the
  settings calls, the forms with an uncertainty, and the copybooks in `cobol/copy/`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
