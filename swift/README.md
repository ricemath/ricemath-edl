# Swift package

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Entry, descent and landing mathematics for Swift 6 on Linux. The package calls the C library
of this project. It has no Swift dependency. The parts for iPhone and Mac are not in this release.
Use SI units; another unit is in the argument name. These formulas give first estimates.

## Install

Build the C library from a checkout:

```sh
nice -n 10 cargo build -j 2 --release --offline --locked -p ricemath-edl-capi
```

Add a path dependency on the `swift/` folder to your `Package.swift`:

```swift
.package(path: "../ricemath-edl/swift")
```

Add `.product(name: "RiceMathEdl", package: "swift")` to the dependencies of your target.
Give the absolute path of `target/release` to the linker and the loader. For example, from this
checkout, run the included example with:

```sh
swift run --package-path swift --scratch-path target/swift \
  -Xlinker -L -Xlinker "$PWD/target/release" \
  -Xlinker -rpath -Xlinker "$PWD/target/release" RiceMathEdlExample
```

## First call

This complete example is also the program `RiceMathEdlExample`:

```swift
import Foundation
import RiceMathEdl

let frequency = try Edl.plasmaFrequency(Double(1e18))
print(String(format: "plasma frequency: %.4e Hz", frequency))
let diameter = try Edl.canopyDiameterU([Measured(40, 1), Measured(0.8, 0.02)])
print(String(format: "canopy diameter: %.4f m, std dev %.4f m", diameter.value, diameter.stdDev))
do {
    _ = try Edl.plasmaFrequency(Double.nan)
} catch let error as EdlError {
    print("error kind: \(error.kind), argument: \(error.argument)")
}
```

The output is:

```text
plasma frequency: 8.9787e+09 Hz
canopy diameter: 7.9788 m, std dev 0.1410 m
error kind: outOfRange, argument: electron_density
```

## Calls and results

`Edl.descentRate(mass, gravity, density, dragArea)` gives a `Double`. Each scalar call has a
`Float` overload. A Float input is converted to Double for the calculation and the result is
converted to Float. `plasmaRefractiveIndex` gives a `Pair` with fields `re` and `im`.
The unit of each input and result is in the table below.

An uncertain call, such as `Edl.canopyDiameterU(inputs)`, takes an array of `Measured` values
in the order of the plain call. Each value has `value` and `stdDev`. A zero standard deviation
means exact. The result has `value`, `stdDev`, `warning` and `input`. A warning is a note:
`nearLimit` means near an input limit; `outsideCalibration` means outside the calibration range.
The `input` field names that input. `none` means no note.

The `Propagate` calls take arrays of values and standard deviations, and an optional flat
correlation matrix in row order. They give `value` and `gradient`. The matrix has one row and
column per input. The gradient has one entry per input (real part first for a pair).

`Batch` calls take arrays of equal length and give an array. They also have Float forms.
An error has the index of the element that failed. An empty batch gives an empty array.

## Read an error

Calls throw `EdlError`. Read `kind`, `argument` and `reason`. For config text, `line` starts
at 1, and `start` and `end` give the byte range. `outOfRange` means an input is outside its
range; `badStdDev` means a standard deviation is invalid. A warning in a valid result does
not throw an error.

## Settings

Use `try Settings()` for the defaults. `get(key)` gives a `Measured`; `set(key, value)` changes
one number. `setFraction(key, numerator, denominator)` sets an exact fraction. `setNamed(key, set)`
selects a named calibration. `applyYaml(text)`, `applyEnvText(text)` and `applyEnvVar(name, value)`
parse text that you supply. They do not open files or read process variables. `yaml()` writes the
settings, `fingerprint()` identifies them, and `validate()` checks them. `Settings.info()` gives
units and citations. Do not change one Settings object from two threads at the same time.

The `With` calls take settings or a calibration key as the first argument. The `U`, `Propagate`
and `Batch` calls have named `settings:` or `calibration:` arguments when the C function needs them.
Convective heating needs a calibration key, such as `tr_r376_air` or `sutton_graves_mars`.

## Functions and units

The Float and uncertain forms share each plain function's line. The `Propagate` form shares it
too. Argument order follows the named plain call. The full descriptions are in
[Functions](../docs/pages/functions.md).

<!-- BEGIN GENERATED FUNCTIONS -->
| Function | Inputs and result units |
| --- | --- |
| `Edl.ablatedMassPerArea(...)` | J/m^2, J/kg; result kg/m^2 |
| `Edl.ballisticCoefficient(...)` | mass kg, drag_coefficient 1, area m^2; result kg/m^2 |
| `Edl.ballisticEntrySpeed(...)` | m/s, rad, kg/m^3, m, kg/m^2 |
| `Edl.ballisticEntrySpeedBatch(...)` | m/s, rad, kg/m^3, m, kg/m^2 |
| `Edl.ballisticPeakDeceleration(...)` | m/s, rad, m; result m/s^2 |
| `Edl.ballisticPeakDecelerationG(...)` | m/s, rad, m; result g |
| `Edl.ballisticPeakDensity(...)` | kg/m^2, rad, m; result kg/m^3 |
| `Edl.ballisticPeakSpeed(...)` | m/s |
| `Edl.canopyDiameter(...)` | m^2, none; result m |
| `Edl.canopyDiameterBatch(...)` | m^2, none; result m |
| `Edl.convectiveHeatFlux(...)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.convectiveHeatFluxBatch(...)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.convectiveHeatFluxEnthalpy(...)` | Pa, m, J/kg, J/kg; result W/m^2 |
| `Edl.criticalElectronDensity(...)` | Hz; result 1/m^3 |
| `Edl.criticalElectronDensityWith(...)` | Hz; result 1/m^3 |
| `Edl.debyeLength(...)` | K, 1/m^3; result m |
| `Edl.debyeLengthWith(...)` | K, 1/m^3; result m |
| `Edl.descentRate(...)` | kg, m/s^2, kg/m^3, m^2; result m/s |
| `Edl.descentRateBatch(...)` | kg, m/s^2, kg/m^3, m^2; result m/s |
| `Edl.dragAreaForRate(...)` | kg, m/s^2, kg/m^3, m/s; result m^2 |
| `Edl.dragAreaForRateBatch(...)` | kg, m/s^2, kg/m^3, m/s; result m^2 |
| `Edl.electronDensity(...)` | K, Pa, eV, no unit; result 1/m^3 |
| `Edl.electronDensityWith(...)` | K, Pa, eV, no unit; result 1/m^3 |
| `Edl.fayRiddellHeatFlux(...)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 |
| `Edl.fayRiddellHeatFluxWith(...)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 |
| `Edl.fillingTime(...)` | none, m, m/s; result s |
| `Edl.fillingTimeBatch(...)` | none, m, m/s; result s |
| `Edl.glideRange(...)` | m, m/s^2, m/s, 1; result m |
| `Edl.glideSpeed(...)` | m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s |
| `Edl.ionizationFraction(...)` | K, Pa, eV, no unit; result no unit |
| `Edl.ionizationFractionWith(...)` | K, Pa, eV, no unit; result no unit |
| `Edl.isBlackedOut(...)` | 1/m^3, Hz; result flag |
| `Edl.isBlackedOutWith(...)` | 1/m^3, Hz; result flag |
| `Edl.landingEllipse(...)` | m^2, none; result m, m, rad, none |
| `Edl.layerAttenuationDb(...)` | 1/m^3, Hz, 1/s, m; result dB |
| `Edl.layerAttenuationDbWith(...)` | 1/m^3, Hz, 1/s, m; result dB |
| `Edl.mixtureCoefficient(...)` | kg s^-1 m^-3/2 atm^-1/2, mass fractions |
| `Edl.newtonianVelocityGradient(...)` | m, Pa, Pa, kg/m^3; result 1/s |
| `Edl.openingLoad(...)` | Pa, m^2, none, none; result N |
| `Edl.openingLoadG(...)` | Pa, m^2, none, none, kg; result g |
| `Edl.openingLoadGWith(...)` | Pa, m^2, none, none, kg; result g |
| `Edl.plasmaAttenuationDbPerM(...)` | 1/m^3, Hz, 1/s; result dB/m |
| `Edl.plasmaAttenuationDbPerMBatch(...)` | 1/m^3, Hz, 1/s; result dB/m |
| `Edl.plasmaAttenuationDbPerMWith(...)` | 1/m^3, Hz, 1/s; result dB/m |
| `Edl.plasmaFrequency(...)` | 1/m^3; result Hz |
| `Edl.plasmaFrequencyBatch(...)` | 1/m^3; result Hz |
| `Edl.plasmaFrequencyWith(...)` | 1/m^3; result Hz |
| `Edl.plasmaRefractiveIndex(...)` | 1/m^3, Hz, 1/s; result no unit |
| `Edl.plasmaRefractiveIndexWith(...)` | 1/m^3, Hz, 1/s; result no unit |
| `Edl.radiativeEquilibriumTemperature(...)` | W/m^2, 1; result K |
| `Edl.radiativeEquilibriumTemperatureWith(...)` | W/m^2, 1; result K |
| `Edl.radiativeHeatFluxVenus(...)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.radiativeHeatFluxVenusWith(...)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.recessionDepth(...)` | J/m^2, J/kg, kg/m^3; result m |
| `Edl.shockStandoffRatio(...)` | 1, 1, 1; result 1 |
| `Edl.windDrift(...)` | m, m/s, m/s, m/s; result m, m, s |
| `Edl.withinDeploymentLimits(...)` | none, Pa |
<!-- END GENERATED FUNCTIONS -->

### Arrays and records

`mixtureCoefficient(keys, fractions)` takes gas set keys and mass fractions (no unit) and gives
`Measured` in the units of the convective enthalpy coefficient. `isBlackedOut(density, frequency)`
takes 1/m^3 and Hz and gives Bool. `withinDeploymentLimits(mach, pressure, limits)` takes no unit
and Pa and gives Bool fields for each limit. `DeploymentLimits` has Mach limits (no unit) and
pressure limits in Pa.

`windDrift(heights, rates, east, north)` takes layer heights in m and speeds in m/s. It gives
`eastM`, `northM` in m and `timeS` in s. `landingEllipse(covariance, k)` takes four covariance
entries in m^2 and a scale with no unit. It gives `majorM`, `minorM` in m, `angleRad` in rad and
`shareInside` with no unit.

## Release notes

- 0.1.0 (not released): Swift 6 package for Linux, scalar and Float calls, uncertain and correlated
  results, settings, array calls, errors and a complete example. Use a path dependency from a checkout.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
