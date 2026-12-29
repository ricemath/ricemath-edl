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
| `Edl.ablatedMassPerArea(heatLoad, effectiveHeatOfAblation)` | J/m^2, J/kg; result kg/m^2 |
| `Edl.ballisticCoefficient(mass, dragCoefficient, area)` | mass kg, drag_coefficient 1, area m^2; result kg/m^2 |
| `Edl.ballisticEntrySpeed(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient)` | m/s, rad, kg/m^3, m, kg/m^2; result m/s |
| `Edl.ballisticEntrySpeedBatch(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient)` | m/s, rad, kg/m^3, m, kg/m^2; result m/s (arrays; units for each element) |
| `Edl.ballisticPeakDeceleration(entrySpeed, entryAngle, scaleHeight)` | m/s, rad, m; result m/s^2 |
| `Edl.ballisticPeakDecelerationG(entrySpeed, entryAngle, scaleHeight)` | m/s, rad, m; result g |
| `Edl.ballisticPeakDensity(ballisticCoefficient, entryAngle, scaleHeight)` | kg/m^2, rad, m; result kg/m^3 |
| `Edl.ballisticPeakSpeed(entrySpeed)` | m/s; result m/s |
| `Edl.canopyDiameter(dragArea, dragCoefficient)` | m^2, none; result m |
| `Edl.canopyDiameterBatch(dragArea, dragCoefficient)` | m^2, none; result m (arrays; units for each element) |
| `Edl.convectiveHeatFlux(density, speed, noseRadius, calibration)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.convectiveHeatFluxBatch(density, speed, noseRadius, calibration:)` | kg/m^3, m/s, m; result W/m^2 (arrays; units for each element) |
| `Edl.convectiveHeatFluxEnthalpy(stagnationPressure, noseRadius, stagnationEnthalpy, wallEnthalpy, calibration)` | Pa, m, J/kg, J/kg; result W/m^2 |
| `Edl.criticalElectronDensity(frequency)` | Hz; result 1/m^3 |
| `Edl.criticalElectronDensityWith(settings, frequency)` | Hz; result 1/m^3 |
| `Edl.debyeLength(temperature, electronDensity)` | K, 1/m^3; result m |
| `Edl.debyeLengthWith(settings, temperature, electronDensity)` | K, 1/m^3; result m |
| `Edl.descentRate(mass, gravity, density, dragArea)` | kg, m/s^2, kg/m^3, m^2; result m/s |
| `Edl.descentRateBatch(mass, gravity, density, dragArea)` | kg, m/s^2, kg/m^3, m^2; result m/s (arrays; units for each element) |
| `Edl.dragAreaForRate(mass, gravity, density, rate)` | kg, m/s^2, kg/m^3, m/s; result m^2 |
| `Edl.dragAreaForRateBatch(mass, gravity, density, rate)` | kg, m/s^2, kg/m^3, m/s; result m^2 (arrays; units for each element) |
| `Edl.electronDensity(temperature, pressure, ionizationEnergyEv, partitionRatio)` | K, Pa, eV, no unit; result 1/m^3 |
| `Edl.electronDensityWith(settings, temperature, pressure, ionizationEnergyEv, partitionRatio)` | K, Pa, eV, no unit; result 1/m^3 |
| `Edl.fayRiddellHeatFlux(rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 |
| `Edl.fayRiddellHeatFluxWith(calibration, rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 |
| `Edl.fillingTime(fillConstant, nominalDiameter, speed)` | none, m, m/s; result s |
| `Edl.fillingTimeBatch(fillConstant, nominalDiameter, speed)` | none, m, m/s; result s (arrays; units for each element) |
| `Edl.glideRange(radius, gravity, speed, ld)` | m, m/s^2, m/s, 1; result m |
| `Edl.glideSpeed(radius, gravity, density, ballisticCoefficient, ld, bank)` | m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s |
| `Edl.ionizationFraction(temperature, pressure, ionizationEnergyEv, partitionRatio)` | K, Pa, eV, no unit; result no unit |
| `Edl.ionizationFractionWith(settings, temperature, pressure, ionizationEnergyEv, partitionRatio)` | K, Pa, eV, no unit; result no unit |
| `Edl.isBlackedOut(density, frequency)` | 1/m^3, Hz; result Bool |
| `Edl.isBlackedOut(density, frequency, settings:)` | 1/m^3, Hz; result Bool |
| `Edl.landingEllipse(covarianceM2, k)` | m^2, 1; result axes m, angle rad, share 1 |
| `Edl.layerAttenuationDb(electronDensity, frequency, collisionFrequency, thickness)` | 1/m^3, Hz, 1/s, m; result dB |
| `Edl.layerAttenuationDbWith(settings, electronDensity, frequency, collisionFrequency, thickness)` | 1/m^3, Hz, 1/s, m; result dB |
| `Edl.mixtureCoefficient(keys, fractions)` | set keys, mass fractions (1); result sqrt(kg)/m |
| `Edl.newtonianVelocityGradient(noseRadius, pE, pInf, rhoE)` | m, Pa, Pa, kg/m^3; result 1/s |
| `Edl.openingLoad(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor)` | Pa, m^2, none, none; result N |
| `Edl.openingLoadG(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass)` | Pa, m^2, none, none, kg; result g |
| `Edl.openingLoadGWith(settings, dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass)` | Pa, m^2, none, none, kg; result g |
| `Edl.plasmaAttenuationDbPerM(electronDensity, frequency, collisionFrequency)` | 1/m^3, Hz, 1/s; result dB/m |
| `Edl.plasmaAttenuationDbPerMBatch(electronDensity, frequency, collisionFrequency)` | 1/m^3, Hz, 1/s; result dB/m (arrays; units for each element) |
| `Edl.plasmaAttenuationDbPerMWith(settings, electronDensity, frequency, collisionFrequency)` | 1/m^3, Hz, 1/s; result dB/m |
| `Edl.plasmaFrequency(electronDensity)` | 1/m^3; result Hz |
| `Edl.plasmaFrequencyBatch(electronDensity)` | 1/m^3; result Hz (arrays; units for each element) |
| `Edl.plasmaFrequencyWith(settings, electronDensity)` | 1/m^3; result Hz |
| `Edl.plasmaRefractiveIndex(electronDensity, frequency, collisionFrequency)` | 1/m^3, Hz, 1/s; result no unit |
| `Edl.plasmaRefractiveIndexWith(settings, electronDensity, frequency, collisionFrequency)` | 1/m^3, Hz, 1/s; result no unit |
| `Edl.radiativeEquilibriumTemperature(heatFlux, emissivity)` | W/m^2, 1; result K |
| `Edl.radiativeEquilibriumTemperatureWith(settings, heatFlux, emissivity)` | W/m^2, 1; result K |
| `Edl.radiativeHeatFluxVenus(density, speed, noseRadius)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.radiativeHeatFluxVenusWith(calibration, density, speed, noseRadius)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.recessionDepth(heatLoad, effectiveHeatOfAblation, density)` | J/m^2, J/kg, kg/m^3; result m |
| `Edl.shockStandoffRatio(mach, a, b)` | 1, 1, 1; result 1 |
| `Edl.windDrift(heightsM, ratesMPerS, eastMPerS, northMPerS)` | m, m/s, m/s, m/s; result east m, north m, time s |
| `Edl.withinDeploymentLimits(mach, pressurePa, limits)` | 1, Pa, limits; result Bool fields |
<!-- END GENERATED FUNCTIONS -->

### Arrays and records

`mixtureCoefficient(keys, fractions)` takes gas set keys and mass fractions (no unit) and gives
`Measured` in sqrt(kg)/m for the convective enthalpy coefficient. `isBlackedOut(density, frequency)`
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
