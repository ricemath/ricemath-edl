# Ricemath.Edl

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Formulas for atmospheric entry, heating, radio blackout and parachute descent, for C# and .NET.
The assembly `Ricemath.Edl` calls the C library of `ricemath-edl`. It gives plain numbers and structs.
The NuGet package `RiceMath.Edl` holds the native library of each platform, so you install no C library.

## Install

```sh
dotnet add package RiceMath.Edl
```

The package has no dependency. It holds one native file for each of these platforms: `linux-x64`, `linux-arm64`,
`osx-x64`, `osx-arm64` and `win-x64`. The program finds that file with no setting.

To build from the source folder instead:

You need the .NET SDK 10 and a Rust toolchain. From the root of the source folder:

```sh
cargo build --release -p ricemath-edl-capi
dotnet build csharp/Ricemath.Edl/Ricemath.Edl.csproj -c Release
```

Add a project reference to `csharp/Ricemath.Edl/Ricemath.Edl.csproj`. The program finds the C library
`libricemath_edl_capi` (`.so`, `.dylib` or `.dll`) in the folder of the program, in the file that the variable
`RMEDL_CSHARP_LIB` names, or in `target/release` or `target/debug` above the program.

## Example

```cs
using Ricemath.Edl;

var rate = Edl.DescentRate(100, 9.80665, 1.225, 40);
Console.WriteLine($"descent rate {rate:F4} m/s");
var u = Edl.DescentRate(new Measured(100, 1), 9.80665, 1.225, 40);
Console.WriteLine($"with uncertainty {u.Value:F4} +- {u.StdDev:F4} m/s");
using var settings = new Settings();
settings.Set("standard_gravity", 9.81, 0.01);
var g = settings.Get("standard_gravity");
Console.WriteLine($"standard_gravity {g.Value} +- {g.StdDev}");
try
{
    Edl.DescentRate(-1, 9.80665, 1.225, 40);
}
catch (EdlException e)
{
    Console.WriteLine($"error {e.Kind}: {e.Argument}");
}
```

The output is:

```text
descent rate 6.3267 m/s
with uncertainty 6.3267 +- 0.0316 m/s
standard_gravity 9.81 +- 0.01
error OutOfRange: mass
```

## Calls

- Each function is a static method of `Edl`, with the Rust name in PascalCase and the Rust argument names in camelCase.
- All units are SI. A unit that is not SI is in the name of the argument. A flight path angle is negative below the horizon.
- A method with a calibration set takes `calibration`, the key of the set (for example `"tr_r376_air"`). A method that uses a setting takes `settings`; without it the method uses `Settings.Default`.
- Each method has the array form `...Batch` where the library has one: the arguments are `double[]` of the same length and the result is a `double[]`.

## Errors

A wrong call throws `EdlException`. It has `Kind` (for example `OutOfRange`, `NotFinite`, `UnknownKey`), `Argument` (the name of the argument or the key),
`Reason` (words), `Line` and `File` (for a config text, else 0 and null) and `Index` (the row of a `...Batch` call, else -1).
The message has the same parts. After an error the settings do not change.

## Uncertain numbers

Give a `Measured(value, stdDev)` for an argument and the method returns an `Uncertain` with `Value`, `StdDev` and `Warning` (null, or the kind and the input name).
A `double` is a `Measured` with a standard deviation of 0. A standard deviation must be 0 or more.
Give `correlation:` (a square `double[,]` with one row for each argument, 1 on the diagonal) to say that the arguments are not independent.
`PlasmaRefractiveIndex` gives a `System.Numerics.Complex` for plain numbers and a pair `(Re, Im)` of `Uncertain` for uncertain numbers.
The rules are in `spec/uncertainty.md`.

## Settings

A function that uses a constant of a paper takes an optional `settings` argument. The C library reads and writes all config text.

```cs
var s = Settings.FromFile("ricemath.yml");       // a YAML file (section edl:)
s.ApplyEnv(new Dictionary<string, string> { ["RICEMATH_EDL_STANDARD_GRAVITY"] = "9.8" });  // or s.ApplyEnv() for the environment
s.Set("constants.speed_of_light", 3.0e8);        // in code; the second number is the standard deviation
Settings.Default = s;                            // the settings that all calls use without `settings`
Console.WriteLine(s.Describe());                 // value, unit, citation and origin of each key
```

- `new Settings()`: the defaults. `Settings.FromFile`, `Settings.FromEnv`, `Settings.LoadEnvFile(".env")` make new settings.
- `Get(key)` gives a `Measured`. `Set(key, value, stdDev)`, `SetFraction(key, num, den)` and `SetNamed(key, setKey)` change one key.
- `Yaml()` writes the settings as YAML text. `Fingerprint()` and `Copy()` work as in the Python package. `Dispose()` frees the memory.
- `Settings.Default` starts from the file that the variable `RICEMATH_CONFIG` names, then the variables `RICEMATH_EDL_*`. You can set it.
- The order is: defaults, file, environment, values that the program sets, the argument `settings` of one call.
- `Describe()` gives the origin of each value: `default`, `file <path>`, `environment variable <name>` or `program`.
  The other pages of the folder `docs/pages` list each key.

## Functions

| Method | Inputs | Units and result | Formula |
|---|---|---|---|
| `Edl.BallisticCoefficient` | mass, drag_coefficient, area | mass kg, drag_coefficient 1, area m^2; result kg/m^2 | beta = m / (Cd A) |
| `Edl.BallisticEntrySpeed` | entry_speed, entry_angle, density, scale_height, ballistic_coefficient | m/s, rad, kg/m^3, m, kg/m^2 | V = V_E exp(rho H / (2 beta sin g_E)) |
| `Edl.BallisticPeakDecelerationG` | entry_speed, entry_angle, scale_height | m/s, rad, m; result g | a / g_0 with a the peak deceleration |
| `Edl.BallisticPeakDeceleration` | entry_speed, entry_angle, scale_height | m/s, rad, m; result m/s^2 | a = -V_E^2 sin g_E / (2 e H) |
| `Edl.BallisticPeakDensity` | ballistic_coefficient, entry_angle, scale_height | kg/m^2, rad, m; result kg/m^3 | rho = -beta sin g_E / H |
| `Edl.BallisticPeakSpeed` | entry_speed | m/s | V = V_E exp(-1/2) |
| `Edl.GlideRange` | radius, gravity, speed, ld | m, m/s^2, m/s, 1; result m | L = (r/2) ld ln(1 / (1 - V^2/(g r))) |
| `Edl.GlideSpeed` | radius, gravity, density, ballistic_coefficient, ld, bank | m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s | V = sqrt(g r / (1 + rho r ld cos(sigma) / (2 beta))) |
| `Edl.AblatedMassPerArea` | heat_load, effective_heat_of_ablation | J/m^2, J/kg; result kg/m^2 | m = Q / q* |
| `Edl.ConvectiveHeatFluxEnthalpy` | stagnation_pressure, nose_radius, stagnation_enthalpy, wall_enthalpy, set | Pa, m, J/kg, J/kg; result W/m^2 | q = K sqrt(p_s/R_n) (h_s - h_w) with p_s in atm (1 atm = 101325 Pa) |
| `Edl.ConvectiveHeatFlux` | density, speed, nose_radius, set | kg/m^3, m/s, m; result W/m^2 | q = k sqrt(rho/R_n) V^3; for a set of the form K: k = K / (2 sqrt(101325)) (p_s = rho V^2, h_s = V^2/2, h_w = 0; an approximation) |
| `Edl.FayRiddellHeatFlux` | rho_e, mu_e, rho_w, mu_w, h_e, h_w, h_dissociation, prandtl, lewis, velocity_gradient | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 | q = C Pr^-0.6 (rho_w mu_w)^0.1 (rho_e mu_e)^0.4 [1 + (Le^0.52 - 1) h_D/h_e] (h_e - h_w) sqrt(du_e/dx) |
| `Edl.NewtonianVelocityGradient` | nose_radius, p_e, p_inf, rho_e | m, Pa, Pa, kg/m^3; result 1/s | du_e/dx = (1/R_n) sqrt(2 (p_e - p_inf) / rho_e) |
| `Edl.RadiativeEquilibriumTemperature` | heat_flux, emissivity | W/m^2, 1; result K | T = (q / (eps sigma))^(1/4) |
| `Edl.RadiativeHeatFluxVenus` | density, speed, nose_radius | kg/m^3, m/s, m; result W/m^2 | q = a V^b rho^1.2 R_n^0.49; 10028 m/s to 12000 m/s: a = 8.497e-63, b = 18; below 10028 m/s: a = 2.195e-22, b = 7.9 |
| `Edl.RecessionDepth` | heat_load, effective_heat_of_ablation, density | J/m^2, J/kg, kg/m^3; result m | s = Q / (q* rho) |
| `Edl.ShockStandoffRatio` | mach, a, b | 1, 1, 1; result 1 | Delta / R = a exp(b / M^2) |
| `Edl.CanopyDiameter` | drag_area, drag_coefficient | m^2, none; result m | sqrt(4 CdS / (pi Cd)) |
| `Edl.DescentRate` | mass, gravity, density, drag_area | kg, m/s^2, kg/m^3, m^2; result m/s | sqrt(2 m g / (rho CdS)) |
| `Edl.DragAreaForRate` | mass, gravity, density, rate | kg, m/s^2, kg/m^3, m/s; result m^2 | 2 m g / (rho v^2) |
| `Edl.FillingTime` | fill_constant, nominal_diameter, speed | none, m, m/s; result s | n D_0 / V (the definition of the fill constant n; n has no default) |
| `Edl.OpeningLoadG` | dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor, mass | Pa, m^2, none, none, kg; result g | q CdS C_x X_1 / (m g_0) |
| `Edl.OpeningLoad` | dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor | Pa, m^2, none, none; result N | q CdS C_x X_1 (C_x and X_1 have no default) |
| `Edl.CriticalElectronDensity` | frequency | Hz; result 1/m^3 | n_c = eps_0 m_e (2 pi f)^2 / e^2 |
| `Edl.DebyeLength` | temperature, electron_density | K, 1/m^3; result m | lambda_D = sqrt(eps_0 k T / (n e^2)); electrons only |
| `Edl.ElectronDensity` | temperature, pressure, ionization_energy_ev, partition_ratio | K, Pa, eV, no unit; result 1/m^3 | n_e = x / (1 + x) p / (k T), x from ionization_fraction; an order of magnitude for air |
| `Edl.IonizationFraction` | temperature, pressure, ionization_energy_ev, partition_ratio | K, Pa, eV, no unit; result no unit | S = 2 g (2 pi m_e k T / h^2)^(3/2) exp(-chi/(k T)); A = S k T / p; x = sqrt(A / (1 + A)), computed with ln A |
| `Edl.LayerAttenuationDb` | electron_density, frequency, collision_frequency, thickness | 1/m^3, Hz, 1/s, m; result dB | thickness times plasma_attenuation_db_per_m; constant density, no reflection at the edges |
| `Edl.PlasmaAttenuationDbPerM` | electron_density, frequency, collision_frequency | 1/m^3, Hz, 1/s; result dB/m | 20 log10(e) (w/c) |Im n| |
| `Edl.PlasmaFrequency` | electron_density | 1/m^3; result Hz | f_p = sqrt(n e^2 / (eps_0 m_e)) / (2 pi) |
| `Edl.PlasmaRefractiveIndex` | electron_density, frequency, collision_frequency | 1/m^3, Hz, 1/s; result no unit | eps = 1 - w_p^2/(w^2 + nu^2) - i (nu/w) w_p^2/(w^2 + nu^2); n = sqrt(eps), real part at least 0; result (real, imaginary) |
| `Edl.IsBlackedOut(electronDensityPerM3, frequencyHz, settings)` | | m^-3, Hz; true when the plasma frequency is above the signal frequency | |
| `Edl.MixtureCoefficient(keys, massFractions)` | | keys of calibration sets and mass fractions; a `Measured` coefficient | |
| `Edl.WithinDeploymentLimits(mach, dynamicPressurePa, limits)` | | a `LimitCheck` with one flag for each limit and `All` | |
| `Edl.WindDrift(layerHeightsM, descentRatesMPerS, windEastMPerS, windNorthMPerS)` | | m, m/s; a `WindDrift` with east and north drift in m and time in s | |
| `Edl.LandingEllipse(covarianceM2, k)` | | 2 by 2 matrix in m^2; a `LandingEllipse` with half axes in m, angle in rad and share inside | |

Write the call as `Edl.Name(...)`. The first four columns are the words of the page `docs/pages/functions.md`.

## Release notes

- 0.1.0: first version. Functions of the modules entry, heating, plasma and parachute, uncertain forms, array forms, settings and errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
