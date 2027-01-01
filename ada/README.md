# ricemath_edl for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Entry, descent and landing mathematics for Ada 2022. This version has the modules `entry` (ballistic entry,
peak deceleration, glide, equations of motion and corridor), `parachute` (descent rate, canopy size, filling
time, opening load, deployment limits, wind drift and landing ellipse), `plasma` (ionization, plasma frequency,
refractive index, attenuation and radio blackout) and `heating` (stagnation-point heat flux, wall temperature
and ablation).

## Install

You need GNAT (Ada 2022) and `gprbuild`. Work from the source folder `ada/`:

```sh
gprbuild -P ricemath_edl.gpr
```

In your own project file write `with "path/to/ada/ricemath_edl.gpr";`. The folder is also an Alire crate
(`alire.toml`). The library has no other dependency.

## Example

```ada
with Ada.Text_IO;
with Ricemath_Edl;           use Ricemath_Edl;
with Ricemath_Edl.Parachute;

procedure Example is
   R : constant Result := Parachute.Descent_Rate (100.0, 9.80665, 1.225, 40.0);
   B : constant Result := Parachute.Descent_Rate (-1.0, 9.80665, 1.225, 40.0);
   U : constant Uncertain_Result :=
     Parachute.Descent_Rate_Propagate ([100.0, 9.80665, 1.225, 40.0], [1.0, 0.0, 0.01, 0.5]);
begin
   Ada.Text_IO.Put_Line ("descent rate:" & Long_Float'Image (R.Value));
   Ada.Text_IO.Put_Line ("error: " & Message (B));
   Ada.Text_IO.Put_Line ("uncertain:" & Long_Float'Image (U.Value) & " +/-" & Long_Float'Image (U.Std_Dev));
end Example;
```

Output:

```text
descent rate: 6.32670078770467E+00
error: argument `mass` is outside its range
uncertain: 6.32670078770467E+00 +/- 5.68425899867869E-02
```

## How to read an error

A function never raises an exception for a bad input. It gives a `Result` with four parts:
`Status` (`Ok`, `Out_Of_Range`, `Not_Finite`, `Bad_Setting`, `Bad_Std_Dev`, `Bad_Correlation`, `Unavailable`), `Value`, `Argument` (the name of the input
that is wrong) and `Reason`. `Message (R)` gives the words: ``argument `mass` is outside its range``.
Check `Status` before you use `Value`.

## How to give an uncertainty

Use the `_Propagate` form (or `_U` with one `Measured` for each input). Give the values and the standard deviations of all inputs, in the order of the
plain function. A standard deviation of 0 means the number is exact. You can give a correlation matrix as the
last argument (unit diagonal, symmetric, positive semidefinite). The result has `Value`, `Std_Dev`, `Gradient`
(the partial derivative for each input) and `Warning`. `Near_Limit` means that an input is within two
standard deviations of the limit of its range.

## Settings

`Ricemath_Edl.Settings` has `Default`, `Get`, `Set`, `Validate`, `Info_Count` (the number of settings) and `Describe`. The function
`Opening_Load_G_With` uses the setting `standard_gravity` (9.80665 m/s^2). Reading a settings file, the
variables `RICEMATH_EDL_*` and writing YAML are not in this version.

## Functions

All units are SI. Each number must be above 0. `Gravity` is in m/s^2, `Density` in kg/m^3, `Mass` in kg.

| Function | Inputs | Result |
|---|---|---|
| `Descent_Rate` | `Mass`, `Gravity`, `Density`, `Drag_Area` (m^2) | `sqrt(2 m g / (rho CdS))` in m/s |
| `Drag_Area_For_Rate` | `Mass`, `Gravity`, `Density`, `Rate` (m/s) | `2 m g / (rho v^2)` in m^2 |
| `Canopy_Diameter` | `Drag_Area` (m^2), `Drag_Coefficient` | `sqrt(4 CdS / (pi Cd))` in m |
| `Filling_Time` | `Fill_Constant`, `Nominal_Diameter` (m), `Speed` (m/s) | `n D_0 / V` in s. The fill constant depends on the canopy and has no default: take it from the data of the maker or from drop tests |
| `Opening_Load` | `Dynamic_Pressure` (Pa), `Drag_Area` (m^2), `Opening_Load_Factor`, `Load_Reduction_Factor` (above 0, at most 1) | `q CdS C_x X_1` in N |
| `Opening_Load_G`, `Opening_Load_G_With` | as `Opening_Load`, and `Mass` (kg) | the same load in g |

| `Within_Deployment_Limits` | `Mach`, `Dynamic_Pressure` (Pa), `Limits` (Mach and pressure windows) | `Limit_Check`: four flags; `All_Within` is true when all four hold |
| `Wind_Drift` | `Layer_Heights` (m), `Descent_Rates` (m/s), `Wind_East`, `Wind_North` (m/s), one value for each layer | drift `East`, `North` (m) and `Time` (s) |
| `Landing_Ellipse` | `Covariance` (2 x 2, m^2), `K` (above 0) | `Major`, `Minor` (m), `Angle` (rad), `Share_Inside` (1) |

Each function of `parachute` has a `_U` form (one `Measured` value and standard deviation for each input) and a
`_Propagate` form (`Opening_Load_G_With` has `Opening_Load_G_U` and `Opening_Load_G_Propagate`).

### Entry

The package is `Ricemath_Edl.Entry_Dynamics`, because `Entry` is a reserved word of Ada. Units are SI: speed
in m/s, an angle in rad (a flight path angle is negative below the horizon), density in kg/m^3, scale height
and radius in m, ballistic coefficient in kg/m^2, gravity in m/s^2. An entry angle is from -pi/2 up to, not
including, 0. Each of the first eight functions has the forms `_U` and `_Propagate`;
`Ballistic_Peak_Deceleration_G` also has `_With` (your settings, `standard_gravity`).

| Function | Inputs | Result |
|---|---|---|
| `Ballistic_Coefficient` | `Mass` (kg), `Drag_Coefficient`, `Area` (m^2) | `m / (Cd A)` in kg/m^2 |
| `Ballistic_Entry_Speed` | `Entry_Speed`, `Entry_Angle`, `Density`, `Scale_Height`, `Ballistic_Coefficient` | speed on a straight path, `V_E exp(rho H / (2 beta sin g_E))` in m/s |
| `Ballistic_Peak_Deceleration` | `Entry_Speed`, `Entry_Angle`, `Scale_Height` | `-V_E^2 sin g_E / (2 e H)` in m/s^2 |
| `Ballistic_Peak_Deceleration_G`, `Ballistic_Peak_Deceleration_G_With` | the same | the same in g (setting `standard_gravity`) |
| `Ballistic_Peak_Density` | `Ballistic_Coefficient`, `Entry_Angle`, `Scale_Height` | density at the peak in kg/m^3 |
| `Ballistic_Peak_Speed` | `Entry_Speed` | speed at the peak, `V_E exp(-1/2)` in m/s |
| `Ballistic_Peak_With_Surface` | `Entry_Speed`, `Entry_Angle`, `Surface_Density`, `Scale_Height`, `Ballistic_Coefficient` | `Peak_Result`: `Reached` is false when the peak lies below the surface; then density, speed and deceleration are the values at the surface |
| `Glide_Speed` | `Radius`, `Gravity`, `Density`, `Ballistic_Coefficient`, `Ld`, `Bank` (rad, -pi to pi) | speed of the equilibrium glide at a small angle in m/s |
| `Glide_Range` | `Radius`, `Gravity`, `Speed` (below `sqrt(g r)`), `Ld` | range of the equilibrium glide in m |
| `Entry_Rates` | `State` (radius, angle, speed, flight path angle), `Density`, `Ballistic_Coefficient`, `Ld`, `Bank`, `Mu` (m^3/s^2) | `Rates_Result`: the time derivatives of the state |
| `Integrate_Entry` | `Model` (`Entry_Model`), `Start`, `Step` (s), `Max_Steps`, `Top_Height` (m), `Store_Every`, `Path` (rows of time and state) | `Entry_Outcome`: end reason (`Ground`, `Left_Atmosphere`, `Step_Limit`), steps, time, state and the peaks of deceleration and dynamic pressure with their heights. Runge-Kutta of order 4 |
| `Entry_Corridor` | `Model`, `Search` (`Corridor_Search`) | `Corridor_Result`: the steepest and shallowest entry angle in rad, by bisection |

`Entry_Rates`, `Integrate_Entry` and `Entry_Corridor` have the plain form only. For an uncertainty, call them
for many draws of the inputs and take the standard deviation of the results.

### Plasma

Units are SI: temperature in K, pressure in Pa, density in 1/m^3, frequency in Hz, length in m. The
ionization energy is in eV (`Ionization_Energy_Ev`) and an attenuation is in dB. Each number is above 0, except
`Electron_Density`, `Collision_Frequency` and `Thickness`, which may be 0. Each function has the forms `_With`
(your settings), `_U` and `_Propagate`; `Is_Blacked_Out` has the plain and `_With` forms.

| Function | Inputs | Result |
|---|---|---|
| `Ionization_Fraction` | `Temperature`, `Pressure`, `Ionization_Energy_Ev`, `Partition_Ratio` | fraction of ionized gas, from the Saha equation (1) |
| `Electron_Density` | the same | electrons per m^3 |
| `Plasma_Frequency` | `Electron_Density` | frequency in Hz |
| `Critical_Electron_Density` | `Frequency` | density in 1/m^3 at which a wave of that frequency is reflected |
| `Debye_Length` | `Temperature`, `Electron_Density` | length in m |
| `Plasma_Refractive_Index` | `Electron_Density`, `Frequency`, `Collision_Frequency` (1/s) | `Re` and `Im` of the refractive index of a cold plasma |
| `Plasma_Attenuation_Db_Per_M` | the same | attenuation in dB/m |
| `Layer_Attenuation_Db` | the same, and `Thickness` (m) | attenuation of the layer in dB |
| `Is_Blacked_Out` | `Electron_Density`, `Frequency` | `Value` is 1.0 when the frequency is below the plasma frequency, else 0.0 |

The plasma functions use the settings `vacuum_permittivity` and the constants `constants.electron_mass`,
`constants.elementary_charge`, `constants.boltzmann_constant`, `constants.planck_constant` and
`constants.speed_of_light`.

### Heating

The package `Ricemath_Edl.Heating` has stagnation-point heating, wall temperature and first heat shield
estimates. Units are SI. A set is chosen by its key: `Sutton_Graves_Mars` (`"sutton_graves_mars"`),
`Tr_R376_Air` and the other `tr_r376_*` keys, `Fay_Riddell_1958` and `Venus_Radiative`. The relations are for one
point, a cold wall and gas in equilibrium.

| Function | Inputs | Result |
|---|---|---|
| `Convective_Heat_Flux` | `Density` (kg/m^3), `Speed` (m/s), `Nose_Radius` (m), `Set_Key` | heat flux in W/m^2, `k sqrt(rho/R_n) V^3` |
| `Convective_Heat_Flux_Enthalpy` | `Stagnation_Pressure` (Pa), `Nose_Radius` (m), `Stagnation_Enthalpy`, `Wall_Enthalpy` (J/kg), `Set_Key` | heat flux in W/m^2, the form of NASA TR R-376; the set is a `tr_r376_*` key |
| `Mixture_Coefficient` | `Keys` (array of `tr_r376_*` keys), `Fractions` (mass fractions that add to 1) | `Value` and `Std_Dev` of `K` of the gas mixture |
| `Newtonian_Velocity_Gradient` | `Nose_Radius` (m), `P_E`, `P_Inf` (Pa), `Rho_E` (kg/m^3) | velocity gradient in 1/s |
| `Fay_Riddell_Heat_Flux` | `Rho_E`, `Mu_E`, `Rho_W`, `Mu_W`, `H_E`, `H_W`, `H_Dissociation`, `Prandtl`, `Lewis`, `Velocity_Gradient` | heat flux in W/m^2 (Fay and Riddell 1958); `_With` takes the set key as first argument |
| `Radiative_Heat_Flux_Venus` | `Density` (kg/m^3), `Speed` (m/s, at most 12000), `Nose_Radius` (m, 0.20 to 0.75) | radiative heat flux in W/m^2 for Venus; `_With` takes the set key as first argument |
| `Radiative_Equilibrium_Temperature` | `Heat_Flux` (W/m^2), `Emissivity` (0 to 1) | wall temperature in K; `_With` takes the settings (`constants.stefan_boltzmann_constant`) |
| `Ablated_Mass_Per_Area` | `Heat_Load` (J/m^2), `Effective_Heat_Of_Ablation` (J/kg) | mass in kg/m^2 |
| `Recession_Depth` | `Heat_Load`, `Effective_Heat_Of_Ablation`, `Density` (kg/m^3) | depth in m |
| `Shock_Standoff_Ratio` | `Mach` (above 1), `A`, `B` | `A exp (B / Mach^2)` |

Each function except `Mixture_Coefficient` has the forms `_U` (one `Measured` for each input) and `_Propagate`
(values, standard deviations and an optional correlation); the forms with a set take the set key first, and
the form with the settings takes the settings first. Near the seam speed of 10028 m/s the Venus relation gives
a `Near_Limit` warning, or `Unavailable` when the step between its two parts is too large.

Not in Ada: use a loop. The array calls (`_batch`) of the other languages.

These are first estimates. Do not use them for a parachute that carries a person.

## Number types

Ada has the plain form and the uncertain forms of each function. The plain form takes `Long_Float` values. The `_U` form takes one `Measured` (a value and its standard uncertainty) for each input and gives both for the result. The `_Propagate` form takes arrays of values and standard uncertainties, and an optional correlation. Both give the same result (from the descent-rate example above):

```ada
Parachute.Descent_Rate_U ((100.0, 1.0), (9.80665, 0.0), (1.225, 0.01), (40.0, 0.5))
--  uncertain: 6.32670078770467E+00 +/- 5.68425899867869E-02
```

Ada has no `_f32`, `_ratio` or `_i64` forms: the library is `f64` only, and Ada has no exact fractions in its result types. Array calls (`_batch`) are a loop over the scalar function.

The random-input test (`ada/tests/random_tests.adb`) reads a table of new random inputs that `tools/random_check.py --table FILE` writes with the Rust results. Point `RICEMATH_RANDOM_TABLE` at the file; without it the test prints one line and passes. It calls each function of the table that Ada has, plain and `_U`, and compares it with the Rust result and with the plain function. To repeat a failure, run the tool again with the `RICEMATH_RANDOM_SEED` that the failure line prints.

## Release notes

Entry, descent and landing mathematics for Ada 2022. This version has the modules `entry` (ballistic entry,
peak deceleration, glide, equations of motion and corridor), `parachute` (descent rate, canopy size, filling
time, opening load, deployment limits, wind drift and landing ellipse), `plasma` (ionization, plasma frequency,
refractive index, attenuation and radio blackout) and `heating` (stagnation-point heat flux, wall temperature
and ablation).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
