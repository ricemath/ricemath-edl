# ricemath-edl for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

Entry, descent and landing mathematics for Go. This library has the formulas for radio blackout in a plasma
layer, for the descent of a parachute, for the heating of a body at the stagnation point and for the entry of a body into an atmosphere. Each function gives a value and an error. It uses only the Go standard library.

## What the library does

- It computes the ionization of a hot gas and the quantities that follow: the electron density, the plasma
  frequency, the Debye length, the refractive index and the loss of a radio wave in a layer.
- It keeps the constants of the formulas in settings. You can see them, change them and write them as YAML.
- It computes the descent rate, the canopy size, the opening load, the wind drift and the landing ellipse of a parachute.
- It computes the heat flux at the stagnation point (convective and radiative), the wall temperature, the ablated
  mass and the recession depth, with uncertain forms.
- It computes the peak deceleration, the speed and the density of a ballistic entry, the speed and range of an equilibrium glide, the rates of the planar equations of motion, a Runge-Kutta integration of an entry and the entry corridor, with uncertain forms.

## Install from the source folder

You need Go 1.24 or later. In your own module, point to the folder `go/` of the source:

```sh
go mod edit -require github.com/ricemath/ricemath-edl/go@v0.0.0
go mod edit -replace github.com/ricemath/ricemath-edl/go=/path/to/ricemath-edl/go
```

Then write `import edl "github.com/ricemath/ricemath-edl/go"`.

## Example

This program is the file `go/example_test.go`.

```go
package edl_test

import (
	"errors"
	"fmt"

	edl "github.com/ricemath/ricemath-edl/go"
)

func Example() {
	f, err := edl.PlasmaFrequency(1e18)
	fmt.Printf("%.4e Hz %v\n", f, err)

	blocked, _ := edl.IsBlackedOut(1e18, 1.57542e9)
	fmt.Println("blacked out:", blocked)

	_, err = edl.PlasmaFrequency(-1)
	var e *edl.Error
	fmt.Println(errors.Is(err, edl.ErrOutOfRange), errors.As(err, &e), e.Argument)
	fmt.Println(err)

	s := edl.DefaultSettings()
	_ = s.Set("vacuum_permittivity", edl.Measured{Value: 8.85e-12, StdDev: 1e-14})
	f2, _ := edl.PlasmaFrequencyWith(&s, 1e18)
	fmt.Printf("%.4e Hz\n", f2)
	// Output:
	// 8.9787e+09 Hz <nil>
	// blacked out: true
	// true true electron_density
	// argument `electron_density` is outside its range
	// 8.9808e+09 Hz
}
```

It prints:

```text
8.9787e+09 Hz <nil>
blacked out: true
true true electron_density
argument `electron_density` is outside its range
8.9808e+09 Hz
```

## How to read an error

A function that cannot give a result returns an `*edl.Error`. It has a `Kind` and the name of the argument or
setting in `Argument`. Use `errors.Is` to test the kind and `errors.As` to read the name.

| Value for `errors.Is` | Meaning |
|---|---|
| `edl.ErrOutOfRange` | An argument is outside the range where the formula holds. |
| `edl.ErrNotFinite` | The result is not a finite number. |
| `edl.ErrBadSetting` | A setting is not finite or is outside its range. |

An error of the settings is an `*edl.ConfigError`. It has a `Kind` (for example `ConfigUnknownKey`), the `Line`
of the text (0 for a call of `Set`) and the byte range `Start`, `End` of the part that is wrong.

## How to give an uncertainty

A number with an uncertainty is `edl.Measured{Value: v, StdDev: s}`. A setting keeps its standard deviation.
`edl.Exact(v)` is a number with a standard deviation of 0.

Each function of the modules plasma, parachute, heating and entry that has a number result has two more forms. `NameU(...)` takes one `edl.Measured` for each input and gives an
`edl.Uncertain` (`Value`, `StdDev` and a `Warning` that is nil or names the input that is near its limit). A function
with a coefficient set or settings takes them as the first argument. `NamePropagate(...)` takes the values and the
standard deviations as slices (one entry for each input, in the order of the plain call) and a correlation matrix
(`nil` for inputs that are not correlated); it gives the output and the gradient. A standard deviation that is
negative or not finite is `edl.ErrBadStdDev`, a correlation matrix that is refused is `edl.ErrBadCorrelation`, and a
result that cannot be given at the point is `edl.ErrUnavailable` (all are `*edl.UncertainError`). The other errors are the
`*edl.Error` of the plain call.
The plasma functions and `OpeningLoadG` take the settings (`nil` for the defaults) as the first argument of `U` and `Propagate`; the standard deviations of the settings are in the variance. `PlasmaRefractiveIndexU` gives the real and the imaginary part, and `PlasmaRefractiveIndexPropagate` gives two `Propagated` values. `PlasmaFrequencyU` gives `edl.ErrUnavailable` for a density 0 with a standard deviation above 0.

## Number types

Each function with a number result has the plain form `Name(...)`. Two more forms carry an uncertainty:

- `NameU(...)` takes one `edl.Measured` (value and standard deviation) for each input and gives an `edl.Uncertain`.
- `NamePropagate(...)` takes the values, the standard deviations and an optional correlation matrix as slices and gives the result and the derivative for each input.

```go
u, _ := edl.DescentRateU(edl.Measured{Value: 80, StdDev: 1}, edl.Measured{Value: 9.81, StdDev: 0.01},
	edl.Measured{Value: 1.2, StdDev: 0.02}, edl.Measured{Value: 20, StdDev: 0.5})
fmt.Printf("%.3f +/- %.3f\n", u.Value, u.StdDev)
p, _ := edl.DescentRatePropagate([]float64{80, 9.81, 1.2, 20}, []float64{1, 0.01, 0.02, 0.5}, nil)
fmt.Printf("%.3f +/- %.3f, %d derivatives\n", p.Output.Value, p.Output.StdDev, len(p.Gradient))
```

```text
8.087 +/- 0.132
8.087 +/- 0.132, 4 derivatives
```

The C header has no single-precision (`_f32`), ratio (`_ratio`) or integer (`_i64`) form, so this package has none.
A function with a list, a structure or a matrix as input (`WindDrift`, `LandingEllipse`, `WithinDeploymentLimits`,
`IntegrateEntry`, `EntryRates`, `BallisticPeakWithSurface`) has the plain form only; the reasons are in
`docs/language-coverage.md`.

The random-input test (`TestRandomInputs`) reads a table of new random inputs with the result of the Rust library for each case, and
calls each function of the table that this package has, by name. It checks the Rust result within `randomRustLimit` and
that the value of each `U` form is the plain result. To repeat a failure, make the table again with
`RICEMATH_RANDOM_SEED=<seed>` (`python3 -I tools/random_check.py --table FILE`); without `RICEMATH_RANDOM_TABLE` the test does nothing.

## Settings

A function that uses a constant has a form with `With` in its name. It takes `*edl.Settings` as the first
argument; `nil` gives the defaults.

| Call | What it does |
|---|---|
| `edl.DefaultSettings()` | The defaults. |
| `edl.SettingsFromFile(path)`, `edl.SettingsFromYAML(text)` | The defaults, then the section `edl` of a YAML text. |
| `s.ApplyEnviron(os.Environ())`, `s.ApplyEnvVar(name, value)`, `s.ApplyEnvText(text)` | The variables `RICEMATH_EDL_*`. A `.` of a key is `__`. |
| `s.Set(key, value)`, `s.SetFraction(key, num, den)`, `s.SetNamed("constants", set)` | Set a value, an exact fraction, or a named set. |
| `s.Get(key)` | Read a value. The key `name_sd` reads the standard deviation. |
| `s.ApplyYAML(text)` | Apply YAML text; return the number of applied lines. |
| `s.YAML()`, `s.Fingerprint()` | Write the settings as YAML; a number that identifies them. |
| `len(edl.SettingsInfo())` | The number of settings metadata entries. |
| `edl.Describe()`, `edl.SettingsInfo()` | Say what each setting is, its unit and its source. |
| `s.Validate()` | Check each value. |

The order is: defaults, file, environment, your own calls, then the settings argument of one call. A key that is
not known, a negative standard deviation and a value outside its range are errors; the settings do not change when a
call gives an error. The keys are `constants` (a named set; the set `codata2022_iau2015`), `constants.<name>`,
`standard_gravity` and `vacuum_permittivity`.

## Functions

Each function has a form `Name(...)` with the default settings and a form `NameWith(settings, ...)` (the plasma functions and `OpeningLoadG`). Units are SI;
the ionization energy is in eV.

| Function | Result |
|---|---|
| `IonizationFraction(temperature, pressure, ionizationEnergyEv, partitionRatio)` | Saha fraction for one kind of atom that loses one electron (no unit). Forms `U` and `Propagate` (settings first). |
| `ElectronDensity(temperature, pressure, ionizationEnergyEv, partitionRatio)` | Electrons in 1/m^3; for air it is an order of magnitude. Forms `U` and `Propagate` (settings first). |
| `PlasmaFrequency(electronDensity)` | Hz. Forms `U` and `Propagate` (settings first). |
| `CriticalElectronDensity(frequency)` | 1/m^3, the inverse of the plasma frequency. Forms `U` and `Propagate` (settings first). |
| `DebyeLength(temperature, electronDensity)` | m, electrons only. Forms `U` and `Propagate` (settings first). |
| `PlasmaRefractiveIndex(electronDensity, frequency, collisionFrequency)` | `re, im, err` of a cold plasma without a magnetic field; the index is 1 for density 0. Forms `U` (two `Uncertain` values) and `Propagate` (two `Propagated` values), settings first. |
| `PlasmaAttenuationDbPerM(electronDensity, frequency, collisionFrequency)` | dB/m. Forms `U` and `Propagate` (settings first). |
| `LayerAttenuationDb(electronDensity, frequency, collisionFrequency, thickness)` | dB for a layer of constant density. Forms `U` and `Propagate` (settings first). |
| `IsBlackedOut(electronDensity, frequency)` | true when the frequency is below the plasma frequency. |
| `DescentRate(mass, gravity, density, dragArea)` | m/s, steady descent. Forms `U` and `Propagate`. |
| `DragAreaForRate(mass, gravity, density, rate)` | m^2, the inverse of the descent rate. Forms `U` and `Propagate`. |
| `CanopyDiameter(dragArea, dragCoefficient)` | m, circular canopy. Forms `U` and `Propagate`. |
| `FillingTime(fillConstant, nominalDiameter, speed)` | s. Forms `U` and `Propagate`. |
| `OpeningLoad(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor)` | N; the load reduction factor is above 0 and at most 1. Forms `U` and `Propagate`. |
| `OpeningLoadG(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass)` | Deceleration in g; `OpeningLoadGWith` uses the setting `standard_gravity`. Forms `U` and `Propagate` (settings first). |
| `WithinDeploymentLimits(mach, dynamicPressure, limits)` | A `LimitCheck` with one flag for each limit and the method `All()`. |
| `WindDrift(layerHeights, descentRates, windEast, windNorth)` | A `WindDriftResult`: east and north drift in m, time in s. |
| `LandingEllipse(covariance, k)` | An `Ellipse`: axes in m, angle in rad, share of landings inside. |
| `ConvectiveHeatFlux(density, speed, noseRadius, set)` | W/m^2, `k sqrt(rho/R_n) V^3`; density in kg/m^3, speed in m/s, nose radius in m. Sets: `edl.SuttonGravesMars`, `edl.TrR376Air`, `TrR376N2`, `TrR376O2`, `TrR376H2`, `TrR376He`, `TrR376Ne`, `TrR376Ar`, `TrR376CO2`, `TrR376NH3`, `TrR376CH4`. Forms `U` and `Propagate` (set first). |
| `ConvectiveHeatFluxEnthalpy(stagnationPressure, noseRadius, stagnationEnthalpy, wallEnthalpy, set)` | W/m^2, the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`; pressure in Pa, enthalpy in J/kg with `0 <= h_w < h_s`. Forms `U` and `Propagate` (set first). |
| `MixtureCoefficient(parts)` | `K` of a gas mixture from its base gases, `1/K^2 = sum c_i/K_i^2`; `parts` is a list of `edl.MixturePart{Set, Fraction}`; make a set with `edl.EnthalpyConvectiveSet`. Gives an `edl.Measured`. |
| `FayRiddellHeatFlux(rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient)` | W/m^2, Fay and Riddell 1958; densities in kg/m^3, viscosities in Pa s, enthalpies in J/kg, velocity gradient in 1/s. `FayRiddellHeatFluxWith(set, ...)` takes the set `edl.FayRiddell1958` or your own. Forms `U` and `Propagate` (set first). |
| `NewtonianVelocityGradient(noseRadius, pE, pInf, rhoE)` | 1/s, `(1/R_n) sqrt(2 (p_e - p_inf)/rho_e)`; pressures in Pa with `p_e > p_inf >= 0`. Forms `U` and `Propagate`. |
| `RadiativeHeatFluxVenus(density, speed, noseRadius)` | W/m^2, two speed ranges; error above 12000 m/s and for a nose radius outside 0.20 to 0.75 m. `RadiativeHeatFluxVenusWith(set, ...)` takes the set `edl.VenusRadiative`. Forms `U` and `Propagate` (set first). |
| `RadiativeEquilibriumTemperature(heatFlux, emissivity)` | K, `(q/(eps sigma))^(1/4)`; heat flux in W/m^2, emissivity in (0, 1]. `RadiativeEquilibriumTemperatureWith(settings, ...)` uses the setting `constants.stefan_boltzmann_constant`. Forms `U` and `Propagate` (settings first). |
| `AblatedMassPerArea(heatLoad, effectiveHeatOfAblation)` | kg/m^2, `Q/q*`; heat load in J/m^2, heat of ablation in J/kg. Forms `U` and `Propagate`. |
| `RecessionDepth(heatLoad, effectiveHeatOfAblation, density)` | m, `Q/(q* rho)`; density in kg/m^3. Forms `U` and `Propagate`. |
| `ShockStandoffRatio(mach, a, b)` | `a exp(b/M^2)`, Mach above 1; `a` and `b` have no default. Forms `U` and `Propagate`. |
| `BallisticCoefficient(mass, dragCoefficient, area)` | kg/m^2, `m / (Cd A)`; mass in kg, area in m^2. Forms `U` and `Propagate`. |
| `BallisticEntrySpeed(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient)` | m/s on a straight path, `V_E exp(rho H / (2 beta sin g_E))`; angle in rad from -pi/2 up to, not including, 0; density in kg/m^3; scale height in m. Forms `U` and `Propagate`. |
| `BallisticPeakDeceleration(entrySpeed, entryAngle, scaleHeight)` | m/s^2, `-V_E^2 sin g_E / (2 e H)`. Forms `U` and `Propagate`. |
| `BallisticPeakDecelerationG(entrySpeed, entryAngle, scaleHeight)` | Peak deceleration in g; `BallisticPeakDecelerationGWith` uses the setting `standard_gravity`; forms `U` and `Propagate` take the settings as first argument. |
| `BallisticPeakDensity(ballisticCoefficient, entryAngle, scaleHeight)` | kg/m^3, density at the peak, `-beta sin g_E / H`. Forms `U` and `Propagate`. |
| `BallisticPeakSpeed(entrySpeed)` | m/s, speed at the peak, `V_E exp(-1/2)`. Forms `U` and `Propagate`. |
| `BallisticPeakWithSurface(entrySpeed, entryAngle, surfaceDensity, scaleHeight, ballisticCoefficient)` | A `BallisticPeak`: `Reached`, density in kg/m^3, speed in m/s and deceleration in m/s^2 at the peak, or at the surface when the peak is below it. Plain form only. |
| `GlideSpeed(radius, gravity, density, ballisticCoefficient, ld, bank)` | m/s, equilibrium glide; radius in m, gravity in m/s^2, bank in rad (-pi to pi). Forms `U` and `Propagate`. |
| `GlideRange(radius, gravity, speed, ld)` | m, `(r/2) ld ln(1/(1 - V^2/(g r)))`, with `V^2 < g r`. Forms `U` and `Propagate`. |
| `EntryRates(state, density, ballisticCoefficient, ld, bank, mu)` | The four rates of the state `(r, theta, V, flight path angle)` in m/s, 1/s, m/s^2 and rad/s; `mu` in m^3/s^2. Plain form only. |
| `IntegrateEntry(model, start, step, maxSteps, topHeight, storeEvery, path)` | An `EntryOutcome`: end reason (`EndGround`, `EndLeftAtmosphere`, `EndStepLimit`), steps, time in s, end state, rows stored in `path`, and the peak deceleration and dynamic pressure with their heights. `model` is an `EntryModel`. Plain form only. |
| `EntryCorridor(model, search)` | A `Corridor`: steepest and shallowest flight path angle in rad, by bisection; `search` is a `CorridorSearch`. Plain form only. |

## Batch calls

Batch calls take one `[]float64` per scalar input and write into the caller's `out []float64`.
All slices must have the length of `out`; nil or empty slices are accepted together.
A `*BatchLengthError` names a mismatched input and leaves `out` unchanged.
Each invalid element becomes NaN; the other elements are still evaluated. The returned
`*BatchElementError` gives the first invalid index and wraps the scalar error for `errors.Is`
and `errors.As`. Valid results have the same bits as scalar calls. Use disjoint slices or
identical input and output slices; shifted overlaps are not supported.

| Call | Result |
|---|---|
| `BallisticEntrySpeedBatch(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient, out)` | Entry speed in m/s. |
| `ConvectiveHeatFluxBatch(density, speed, noseRadius, set, out)` | Heat flux in W/m^2 with the supplied calibration set. |
| `CanopyDiameterBatch(dragArea, dragCoefficient, out)` | Canopy diameter in m. |
| `DescentRateBatch(mass, gravity, density, dragArea, out)` | Descent rate in m/s. |
| `DragAreaForRateBatch(mass, gravity, density, rate, out)` | Drag area in m^2. |
| `FillingTimeBatch(fillConstant, nominalDiameter, speed, out)` | Filling time in s. |
| `PlasmaAttenuationDbPerMBatch(settings, electronDensity, frequency, collisionFrequency, out)` | Attenuation in dB/m; nil settings selects defaults. |
| `PlasmaFrequencyBatch(settings, electronDensity, out)` | Plasma frequency in Hz; nil settings selects defaults. |

## Release notes

- First version: the settings, the config text, the plasma functions and the parachute functions.
- The heating functions, with their `U` and `Propagate` forms and the coefficient sets.
- The `U` and `Propagate` forms of the plasma and parachute functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
