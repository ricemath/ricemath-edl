# Kotlin package

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Entry, descent and landing mathematics for Kotlin: heating, ballistic entry, parachutes and
radio blackout. The package is a thin layer over the Java package. It gives named and default
arguments and results with named fields. The C library does the calculation. Use SI units;
another unit is in the name of the argument.

Use this package on the desktop and server JVM with Java 22 or later. It is not for Android.

## Install

Build from the source folder with `javac` and `kotlinc`. There is no published package yet.
Use a Kotlin compiler that supports JVM target 22.

```sh
nice -n 10 cargo build -j 2 --release --offline --locked -p ricemath-edl-capi
mkdir -p target/kotlin/java
javac --release 22 -d target/kotlin/java java/src/com/ricemath/edl/*.java java/generated/com/ricemath/edl/*.java
kotlinc -Werror -jvm-target 22 -classpath target/kotlin/java -d target/kotlin/package.jar kotlin/src/main/kotlin/com/ricemath/edl/kotlin/*.kt
```

Put `target/kotlin/java`, `target/kotlin/package.jar` and `kotlin-stdlib.jar` on the class path.
The standard library jar is in `../lib` beside the real path of `kotlinc`.
Compile your program with `kotlinc -jvm-target 22` and this class path. Run with
`java --enable-native-access=ALL-UNNAMED -Dricemath.edl.lib="$PWD/target/release/libricemath_edl_capi.so"`
and this class path plus your compiled program. For a file `Example.kt`, the main class is `ExampleKt`.

## First call

Save this complete example as `Example.kt`.

```kotlin
import com.ricemath.edl.kotlin.*

fun main() {
    println("plasma frequency: " + plasmaFrequency(electronDensity = 1.0e18) + " Hz")
    val d = canopyDiameterU(dragArea = Measured(40.0, 1.0),
                           dragCoefficient = Measured(0.8, 0.02))
    println("canopy diameter: ${d.value} m, std dev ${d.stdDev} m")
    val settings = Settings.defaults()
    settings.set("vacuum_permittivity", 9.0e-12)
    val length = debyeLength(temperature = 6000.0, electronDensity = 1.0e18,
                             options = Options(settings = settings))
    println("Debye length: $length m")
    try {
        plasmaFrequency(electronDensity = Double.NaN)
    } catch (e: EdlException) {
        println("error kind: ${e.kind()}, argument: ${e.argument()}")
    }
}
```

The output is:

```text
plasma frequency: 8.97866281133423E9 Hz
canopy diameter: 7.978845608028654 m, std dev 0.14104739588693907 m
Debye length: 5.389247482422673E-6 m
error kind: OutOfRange, argument: electron_density
```

## How the calls look

`plasmaFrequency(electronDensity = density)` returns a `Double`.
`plasmaRefractiveIndex(...)` returns `re` and `im` fields.
Each uncertain call has `U` at the end of its name. Give each input as `Measured(value, stdDev)`;
`Measured(value)` means exact. Results have `value`, `stdDev` and `warning` fields.
The standard deviation has the unit of the value. A null `warning` means there is no note.
A note gives `kind` (`NearLimit` or `OutsideCalibration`) and `input`, the name of the input.
Read the note before you use the result. A note does not mean that the call failed.

Give optional arguments with `options = Options(settings = settings, calibration = "key")`.
For correlated inputs, set `correlation` to a square `Array<DoubleArray>` with one row per input,
1 on the diagonal, and correlations between -1 and 1. The Java package checks the matrix.
The Kotlin package uses `Double`, as does the Java package; there is no `Float` form.
`Settings` and `EdlException` are the Java types. See the [Java page](../java/README.md)
for settings, config text and citations. No native call or calculation is made in Kotlin.

## Read an error

A failed call throws `EdlException`. Read `kind()`, `argument()` and `reason()`.
For config text, `line()` and `file()` locate the error; the first line is 1.
For example, `OutOfRange` names an input outside its range, and `BadStdDev` means that a
standard deviation is negative or not finite. The message includes these fields.

## Number types

Each function takes and gives `Double`. Each function that has an uncertain form also has a
`name` + `U` call (for example `canopyDiameterU`). It takes a `Measured(value, stdDev)` for each
measured input and gives an `Uncertain` with `value` and `stdDev`:

```kotlin
val u = canopyDiameterU(Measured(10.0, 0.1), Measured(1.5, 0.02))
println(u.value)   // the same number as canopyDiameter(10.0, 1.5)
println(u.stdDev)  // the standard uncertainty of that number
```

The C names ending `_u` and `_propagate` both map to the `U` call. The package has no `Float`, ratio or
integer forms, because the C header has none. A function with a list, a structure or a
settings record as input has no uncertain form when `docs/number-forms-reasons.tsv` says so.

Random-input test: the gate draws a new table of inputs with a new seed on each run and calls each
function of the table that this package has. It compares each result with the Rust result (same bits)
and each uncertain value with the plain call. To repeat a failure, run the gate with
`RICEMATH_RANDOM_SEED=<seed>` from the failure message.

## Functions

The table lists inputs and results with units. The `U` form shares the row of the plain call.
Use `options` for settings, calibration sets and correlations. Calls that the Java package
does not expose are listed with a reason, including the C batch calls.
See [the function page](../docs/pages/functions.md) for ranges and formulas.

<!-- BEGIN GENERATED FUNCTIONS -->
| Function | Inputs and result |
| --- | --- |
| `ballisticCoefficient(mass, dragCoefficient, area)` | mass kg, drag_coefficient 1, area m^2; result kg/m^2 |
| `ballisticEntrySpeed(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient)` | m/s, rad, kg/m^3, m, kg/m^2; result m/s |
| `ballisticPeakDecelerationG(entrySpeed, entryAngle, scaleHeight)` | m/s, rad, m; result g |
| `ballisticPeakDeceleration(entrySpeed, entryAngle, scaleHeight)` | m/s, rad, m; result m/s^2 |
| `ballisticPeakDensity(ballisticCoefficient, entryAngle, scaleHeight)` | kg/m^2, rad, m; result kg/m^3 |
| `ballisticPeakSpeed(entrySpeed)` | m/s; result m/s |
| `glideRange(radius, gravity, speed, ld)` | m, m/s^2, m/s, 1; result m |
| `glideSpeed(radius, gravity, density, ballisticCoefficient, ld, bank)` | m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s |
| `ablatedMassPerArea(heatLoad, effectiveHeatOfAblation)` | J/m^2, J/kg; result kg/m^2 |
| `convectiveHeatFluxEnthalpy(stagnationPressure, noseRadius, stagnationEnthalpy, wallEnthalpy)` | Pa, m, J/kg, J/kg; result W/m^2 |
| `convectiveHeatFlux(density, speed, noseRadius)` | kg/m^3, m/s, m; result W/m^2 |
| `fayRiddellHeatFlux(rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 |
| `newtonianVelocityGradient(noseRadius, pE, pInf, rhoE)` | m, Pa, Pa, kg/m^3; result 1/s |
| `radiativeEquilibriumTemperature(heatFlux, emissivity)` | W/m^2, 1; result K |
| `radiativeHeatFluxVenus(density, speed, noseRadius)` | kg/m^3, m/s, m; result W/m^2 |
| `recessionDepth(heatLoad, effectiveHeatOfAblation, density)` | J/m^2, J/kg, kg/m^3; result m |
| `shockStandoffRatio(mach, a, b)` | 1, 1, 1; result 1 |
| `canopyDiameter(dragArea, dragCoefficient)` | m^2, none; result m |
| `descentRate(mass, gravity, density, dragArea)` | kg, m/s^2, kg/m^3, m^2; result m/s |
| `dragAreaForRate(mass, gravity, density, rate)` | kg, m/s^2, kg/m^3, m/s; result m^2 |
| `fillingTime(fillConstant, nominalDiameter, speed)` | none, m, m/s; result s |
| `openingLoadG(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass)` | Pa, m^2, none, none, kg; result g |
| `openingLoad(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor)` | Pa, m^2, none, none; result N |
| `criticalElectronDensity(frequency)` | Hz; result 1/m^3 |
| `debyeLength(temperature, electronDensity)` | K, 1/m^3; result m |
| `electronDensity(temperature, pressure, ionizationEnergyEv, partitionRatio)` | K, Pa, eV, no unit; result 1/m^3 |
| `ionizationFraction(temperature, pressure, ionizationEnergyEv, partitionRatio)` | K, Pa, eV, no unit; result no unit |
| `layerAttenuationDb(electronDensity, frequency, collisionFrequency, thickness)` | 1/m^3, Hz, 1/s, m; result dB |
| `plasmaAttenuationDbPerM(electronDensity, frequency, collisionFrequency)` | 1/m^3, Hz, 1/s; result dB/m |
| `plasmaFrequency(electronDensity)` | 1/m^3; result Hz |
| `plasmaRefractiveIndex(electronDensity, frequency, collisionFrequency)` | 1/m^3, Hz, 1/s; result no unit |
| `mixtureCoefficient(keys, massFractions)` | gas keys, mass fractions 1; result K and standard deviation in kg s^-1 m^-3/2 atm^-1/2 |
| `isBlackedOut(electronDensityPerM3, frequencyHz)` | electron density 1/m^3, frequency Hz; result Boolean |
| `withinDeploymentLimits(mach, dynamicPressurePa, limits)` | Mach 1, dynamic pressure Pa, limits 1 and Pa; result limit flags |
| `windDrift(layerHeightsM, descentRatesMPerS, windEastMPerS, windNorthMPerS)` | layer heights m, descent rates m/s, winds m/s; result east m, north m, time s |
| `landingEllipse(covarianceM2, k)` | covariance m^2, k 1; result axes m, angle rad, share 1 |
| `rm_edl_settings_size` | The Java Settings class hides this C layout or metadata call; use describeRows(). |
| `rm_edl_settings_align` | The Java Settings class hides this C layout or metadata call; use describeRows(). |
| `rm_edl_settings_info_count` | The Java Settings class hides this C layout or metadata call; use describeRows(). |
| `rm_edl_settings_info` | The Java Settings class hides this C layout or metadata call; use describeRows(). |
| `rm_edl_entry_ballistic_entry_speed_batch` | The Java package does not expose this C batch call; use scalar calls. Inputs are arrays: m/s, rad, kg/m^3, m, kg/m^2; result m/s |
| `rm_edl_heating_convective_heat_flux_batch` | The Java package does not expose this C batch call; use scalar calls. Inputs are arrays: kg/m^3, m/s, m; result W/m^2 |
| `rm_edl_plasma_plasma_attenuation_db_per_m_batch` | The Java package does not expose this C batch call; use scalar calls. Inputs are arrays: 1/m^3, Hz, 1/s; result dB/m |
| `rm_edl_plasma_plasma_frequency_batch` | The Java package does not expose this C batch call; use scalar calls. Inputs are arrays: 1/m^3; result Hz |
| `rm_edl_parachute_descent_rate_batch` | The Java package does not expose this C batch call; use scalar calls. Inputs are arrays: kg, m/s^2, kg/m^3, m^2; result m/s |
| `rm_edl_parachute_drag_area_for_rate_batch` | The Java package does not expose this C batch call; use scalar calls. Inputs are arrays: kg, m/s^2, kg/m^3, m/s; result m^2 |
| `rm_edl_parachute_canopy_diameter_batch` | The Java package does not expose this C batch call; use scalar calls. Inputs are arrays: m^2, none; result m |
| `rm_edl_parachute_filling_time_batch` | The Java package does not expose this C batch call; use scalar calls. Inputs are arrays: none, m, m/s; result s |
| `rm_edl_settings_apply_env_var` | The Java Settings class does not expose the single-variable C call; use applyEnv(Map). |
<!-- END GENERATED FUNCTIONS -->

## Release notes

- 0.1.0 (not released): Kotlin calls over the Java package, named and default arguments,
  named result fields, uncertain calls, settings, replay tests and the example above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
