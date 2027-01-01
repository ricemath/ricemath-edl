# Java package com.ricemath.edl

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Entry, descent and landing mathematics for Java: heating, ballistic entry, parachutes and radio
blackout. The package calls the Rust library `ricemath-edl` through its C interface with the Foreign
Function and Memory API. It needs Java 22 or later and has no dependency. Every number that a paper
measured is a setting with a citation, and a call can carry an uncertainty. SI units everywhere;
another unit is in the name of the argument.

## Install

Add one dependency. The jar holds the native library of each platform, so no C library is needed.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-edl</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-edl:0.1.0'
```

Run your program with `--enable-native-access=ALL-UNNAMED`. The jar holds libraries for these platforms:

- linux-x86_64
- linux-aarch64
- macos-x86_64
- macos-aarch64
- windows-x86_64

With no setting, the package reads `native/<os>-<arch>/<file>` from the jar, writes it to a private
temporary folder, loads it and removes it at the end. A platform that the jar does not hold gives an
error that names the platform and the property `ricemath.edl.lib`. A library path in the system property
`ricemath.edl.lib` or in the variable `JRICEMATHEDL_LIB` goes first.

## Build from source

Build the C library, then compile the package from the source folder. No network is needed.

```sh
cargo build --release -p ricemath-edl-capi
mkdir -p build
javac --release 22 -d build java/src/com/ricemath/edl/*.java java/generated/com/ricemath/edl/*.java
```

Put the folder `build` on the class path. In a checkout the package also looks in `java/lib/`, then in
`target/release` and `target/debug` (the current folder and each folder above it).

## First call

This is the file `java/examples/Example.java`. It makes a plain call, an uncertain call, a call with a
setting, and a call that fails.

```java
import com.ricemath.edl.Edl;
import com.ricemath.edl.EdlException;
import com.ricemath.edl.Measured;
import com.ricemath.edl.Options;
import com.ricemath.edl.Settings;
import com.ricemath.edl.Uncertain;

public final class Example {
    public static void main(String[] args) {
        // A plain call: the plasma frequency in Hz for an electron density in 1/m^3.
        System.out.println("plasma frequency: " + Edl.plasmaFrequency(1.0e18) + " Hz");

        // An uncertain call: each input has a standard deviation.
        Uncertain d = Edl.canopyDiameterU(new Measured(40.0, 1.0), new Measured(0.8, 0.02));
        System.out.println("canopy diameter: " + d.value() + " m, std dev " + d.stdDev() + " m");

        // A call with settings: one constant changes.
        Settings settings = Settings.defaults();
        settings.set("vacuum_permittivity", 9.0e-12);
        double length = Edl.debyeLength(Options.NONE.withSettings(settings), 6000.0, 1.0e18);
        System.out.println("Debye length: " + length + " m");

        // An error: the electron density is not valid.
        try {
            Edl.plasmaFrequency(Double.NaN);
        } catch (EdlException e) {
            System.out.println("error kind: " + e.kind() + ", argument: " + e.argument());
        }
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

- `Edl.name(inputs)` gives a `double`. A function with two results (`plasmaRefractiveIndex`) gives a
  record with the fields `re` and `im`.
- `Edl.nameU(inputs)` takes `Measured` inputs and gives an `Uncertain` (a record with `value`, `stdDev`
  and `warning`). `Warning` has `kind` (`NearLimit` or `OutsideCalibration`) and `input`.
- A second form of each call takes `Options` as first argument: `Options.NONE.withSettings(s)`,
  `.withCalibration("key")`, `.withCorrelation(matrix)`.
- A function that needs a calibration set takes its key with `withCalibration`. Some functions have a
  default key; the others fail with the kind `UnknownSet` when you give none.

## How to give an uncertainty

Give each uncertain input as `new Measured(value, stdDev)`. An exact input is `Measured.exact(value)`.
The inputs are independent. To give their correlation, give a square matrix with one row for each input
(1 on the diagonal, between -1 and 1 elsewhere) to `withCorrelation`. A matrix of the wrong size or with
a value outside the range fails with the kind `BadCorrelation`. A standard deviation below 0 fails with
the kind `BadStdDev`. The result has a standard deviation and, when an input is near its limit or outside
its calibration, a `Warning` with the name of the input. An exact input gives the same value as the plain
call.

## Read an error

Each error is an `EdlException` (unchecked) with `kind()`, `argument()`, `reason()`, and for a config text
`line()` (first line is 1) and `file()`. The text of the message has all of them. A failed call changes
nothing. A wrong input gives a kind such as `OutOfRange` or `NotFinite`; a wrong config text gives a kind
such as `UnknownKey`, `BadNumber` or `BadSyntax`.

## Settings

A setting is a number with a standard deviation, a unit and a citation. The class `Settings` holds them.
The C library reads the config text; Java opens the files and reads the variables.

| What you want | Call |
| --- | --- |
| The defaults | `Settings.defaults()` |
| Settings from a file | `Settings.fromFile(Path.of("ricemath.yml"))` |
| Settings from the variables `RICEMATH_EDL_*` | `Settings.fromEnv(System.getenv())` |
| Settings from text | `s.applyYaml(text)`, `s.applyEnvText(text)` |
| Change one number | `s.set("vacuum_permittivity", 8.85e-12)`, with a standard deviation: `s.set(key, value, stdDev)`, exact: `s.setFraction(key, 1, 4)` |
| Choose a set | `s.setNamed("constants", "codata2022_iau2015")` |
| Read one number | `s.get("standard_gravity")` gives a `Measured` |
| Make the default of the process | `Settings.setDefault(s)` |
| Write as YAML | `s.yaml()` |
| Describe | `s.describe()` (text) or `s.describeRows()` |

A settings file:

```yaml
edl:
  standard_gravity: 9.8
  constants:
    speed_of_light: 3e8
```

In a variable name, a `.` of a key is `__`: `RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT=3e8`.
Order of sources: the defaults, the file that the variable `RICEMATH_CONFIG` names, the variables
`RICEMATH_EDL_*`, values that your program sets, the `Options` of one call. No folder is searched.
`Settings.getDefault()` is the object that a call uses when it gets none.

`describe()` gives for each key the value, the standard deviation, the unit, the citation and the origin
(`default`, `file <path>:<line>`, `environment variable <name>` or `program`). `fingerprint()` is one
number for the whole block, and `validate()` checks that each value is finite and in its range.
`Settings` can be read from many threads; do not change one object from two threads at the same time.

## Functions and units

Each function is a static method of `Edl`. The inputs are in the order of the table. Each method also has
the form `nameU` and the form with `Options` as first argument.

| Function | Units |
| --- | --- |
| `Edl.ablatedMassPerArea(double heatLoad, double effectiveHeatOfAblation)` | J/m^2, J/kg; result kg/m^2 |
| `Edl.ballisticCoefficient(double mass, double dragCoefficient, double area)` | mass kg, drag_coefficient 1, area m^2; result kg/m^2 |
| `Edl.ballisticEntrySpeed(double entrySpeed, double entryAngle, double density, double scaleHeight, double ballisticCoefficient)` | m/s, rad, kg/m^3, m, kg/m^2 |
| `Edl.ballisticPeakDeceleration(double entrySpeed, double entryAngle, double scaleHeight)` | m/s, rad, m; result m/s^2 |
| `Edl.ballisticPeakDecelerationG(double entrySpeed, double entryAngle, double scaleHeight)` | m/s, rad, m; result g |
| `Edl.ballisticPeakDensity(double ballisticCoefficient, double entryAngle, double scaleHeight)` | kg/m^2, rad, m; result kg/m^3 |
| `Edl.ballisticPeakSpeed(double entrySpeed)` | m/s |
| `Edl.canopyDiameter(double dragArea, double dragCoefficient)` | m^2, none; result m |
| `Edl.convectiveHeatFlux(double density, double speed, double noseRadius)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.convectiveHeatFluxEnthalpy(double stagnationPressure, double noseRadius, double stagnationEnthalpy, double wallEnthalpy)` | Pa, m, J/kg, J/kg; result W/m^2 |
| `Edl.criticalElectronDensity(double frequency)` | Hz; result 1/m^3 |
| `Edl.debyeLength(double temperature, double electronDensity)` | K, 1/m^3; result m |
| `Edl.descentRate(double mass, double gravity, double density, double dragArea)` | kg, m/s^2, kg/m^3, m^2; result m/s |
| `Edl.dragAreaForRate(double mass, double gravity, double density, double rate)` | kg, m/s^2, kg/m^3, m/s; result m^2 |
| `Edl.electronDensity(double temperature, double pressure, double ionizationEnergyEv, double partitionRatio)` | K, Pa, eV, no unit; result 1/m^3 |
| `Edl.fayRiddellHeatFlux(double rhoE, double muE, double rhoW, double muW, double hE, double hW, double hDissociation, double prandtl, double lewis, double velocityGradient)` | kg/m^3, Pa s, kg/m^3, Pa s, J/kg, J/kg, J/kg, 1, 1, 1/s; result W/m^2 |
| `Edl.fillingTime(double fillConstant, double nominalDiameter, double speed)` | none, m, m/s; result s |
| `Edl.glideRange(double radius, double gravity, double speed, double ld)` | m, m/s^2, m/s, 1; result m |
| `Edl.glideSpeed(double radius, double gravity, double density, double ballisticCoefficient, double ld, double bank)` | m, m/s^2, kg/m^3, kg/m^2, 1, rad; result m/s |
| `Edl.ionizationFraction(double temperature, double pressure, double ionizationEnergyEv, double partitionRatio)` | K, Pa, eV, no unit; result no unit |
| `Edl.layerAttenuationDb(double electronDensity, double frequency, double collisionFrequency, double thickness)` | 1/m^3, Hz, 1/s, m; result dB |
| `Edl.newtonianVelocityGradient(double noseRadius, double pE, double pInf, double rhoE)` | m, Pa, Pa, kg/m^3; result 1/s |
| `Edl.openingLoad(double dynamicPressure, double dragArea, double openingLoadFactor, double loadReductionFactor)` | Pa, m^2, none, none; result N |
| `Edl.openingLoadG(double dynamicPressure, double dragArea, double openingLoadFactor, double loadReductionFactor, double mass)` | Pa, m^2, none, none, kg; result g |
| `Edl.plasmaAttenuationDbPerM(double electronDensity, double frequency, double collisionFrequency)` | 1/m^3, Hz, 1/s; result dB/m |
| `Edl.plasmaFrequency(double electronDensity)` | 1/m^3; result Hz |
| `Edl.plasmaRefractiveIndex(double electronDensity, double frequency, double collisionFrequency)` | 1/m^3, Hz, 1/s; result no unit |
| `Edl.radiativeEquilibriumTemperature(double heatFlux, double emissivity)` | W/m^2, 1; result K |
| `Edl.radiativeHeatFluxVenus(double density, double speed, double noseRadius)` | kg/m^3, m/s, m; result W/m^2 |
| `Edl.recessionDepth(double heatLoad, double effectiveHeatOfAblation, double density)` | J/m^2, J/kg, kg/m^3; result m |
| `Edl.shockStandoffRatio(double mach, double a, double b)` | 1, 1, 1; result 1 |

## Functions with arrays and records

`Edl.mixtureCoefficient(String[] keys, double[] massFractions)` gives a `Measured`.
`Edl.isBlackedOut(density, frequency)` gives a `boolean`. `Edl.withinDeploymentLimits(mach, dynamicPressure, limits)`
takes `Structured.DeploymentLimits` and gives `Structured.LimitCheck`. `Edl.windDrift(heights, rates, east, north)`
gives `Structured.WindDrift`. `Edl.landingEllipse(covariance, k)` takes the 4 numbers of a 2 by 2 covariance, row
by row, and gives `Structured.LandingEllipse`.

The eight native batch calls take one `double[]` per scalar input, in the same order and units.
They return a new `double[]`. All input arrays must have equal lengths; empty arrays give an empty
result. Each output has the same bits as its scalar call. Input arrays stay unchanged, including when
an element fails. An invalid element raises `EdlException` with its zero-based index in `reason()`.
Unequal lengths give `LengthMismatch`; null arrays give `NullPointerException`.

| Batch method | Inputs, in scalar order |
| --- | --- |
| `Edl.ballisticEntrySpeedBatch` | entry speed, entry angle, density, scale height, ballistic coefficient |
| `Edl.convectiveHeatFluxBatch` | density, speed, nose radius |
| `Edl.canopyDiameterBatch` | drag area, drag coefficient |
| `Edl.descentRateBatch` | mass, gravity, density, drag area |
| `Edl.dragAreaForRateBatch` | mass, gravity, density, rate |
| `Edl.fillingTimeBatch` | fill constant, nominal diameter, speed |
| `Edl.plasmaAttenuationDbPerMBatch` | electron density, frequency, collision frequency |
| `Edl.plasmaFrequencyBatch` | electron density |

Each batch method also takes `Options` as its first argument. The plasma methods use those settings,
including `Settings.getDefault()` when no settings are given. `convectiveHeatFluxBatch` requires
`Options.NONE.withCalibration(key)`, with the same calibration keys as the scalar call. A missing or
unknown key gives `UnknownSet`. Batch calls have no uncertain or correlated form; a correlation matrix
gives `BadCorrelation`.

## Release notes

- 0.1.0: the first version. The functions with an uncertain form, the settings (defaults, file,
  variables, text, describe, YAML), the five functions with arrays and records, the uncertain and correlated calls, and the errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
