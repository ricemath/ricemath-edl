# Functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)


This page lists the types now. The functions come with the next tasks.

For the `_u` forms, read the [guide for numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

## In plain words

This library computes the first estimates for a body that enters an atmosphere: speed, braking, heat, radio loss and parachute descent. Every result can carry an uncertainty.

**What you can do with it:**

- Find the strongest braking of a capsule with [`ballistic_peak_deceleration`](#module-entry-ballistic-and-lifting-entry).
- Follow a path step by step with [`integrate_entry`](#module-entry-ballistic-and-lifting-entry).
- Find the heat flux at the nose with [`convective_heat_flux`](#module-heating-stagnation-point-heating-wall-temperature-and-first-heat-shield-estimates).
- Find the wall temperature with [`radiative_equilibrium_temperature`](#module-heating-stagnation-point-heating-wall-temperature-and-first-heat-shield-estimates).
- Find the free electrons of a hot gas with [`electron_density`](#module-plasma-ionization-plasma-quantities-and-radio-blackout).
- Test for radio blackout with [`is_blacked_out`](#module-plasma-ionization-plasma-quantities-and-radio-blackout).
- Find the descent rate with [`descent_rate`](#module-parachute).
- Find the drift in wind with [`wind_drift`](#module-parachute).

**Who uses it:**

- A student of flight mechanics, who needs a check of a hand calculation of the peak load of an entry.
- A designer of a small recovery system, who must size a canopy for a safe landing speed.
- A thermal engineer, who needs a first estimate of the wall temperature of a blunt nose.
- A radio engineer, who asks whether a link survives the plasma around a vehicle.

**Main topics:**

- [Atmospheric entry](https://en.wikipedia.org/wiki/Atmospheric_entry): a body falls into an atmosphere and slows down (module `entry`).
- [Heat shield](https://en.wikipedia.org/wiki/Heat_shield): the heat at the nose of the body and the wall that stands it (module `heating`).
- [Plasma (physics)](https://en.wikipedia.org/wiki/Plasma_(physics)): hot gas that has free electrons and can stop a radio wave (module `plasma`).
- [Parachute](https://en.wikipedia.org/wiki/Parachute): a canopy that slows a load and the wind that moves it (module `parachute`).

## Words to know

- **Uncertainty:** how far a result can lie from the true value. See [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
- **Standard deviation:** the usual size of the scatter of a value. See [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
- **Ballistic coefficient:** how well a body keeps its speed in air. See [Ballistic coefficient](https://en.wikipedia.org/wiki/Ballistic_coefficient).
- **Scale height:** the height over which the air density falls by a factor of e. See [Scale height](https://en.wikipedia.org/wiki/Scale_height).
- **Lift-to-drag ratio:** the lift of a body divided by its drag. See [Lift-to-drag ratio](https://en.wikipedia.org/wiki/Lift-to-drag_ratio).
- **Drag coefficient:** a number for the air force on a shape. See [Drag coefficient](https://en.wikipedia.org/wiki/Drag_coefficient).
- **g (gravity unit):** the pull of gravity on Earth, used as a unit of load. See [g-force](https://en.wikipedia.org/wiki/G-force).
- **Runge-Kutta method:** a step-by-step way to solve a differential equation. See [Runge-Kutta methods](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods).
- **Bisection:** a search that halves an interval until it finds the answer. See [Bisection method](https://en.wikipedia.org/wiki/Bisection_method).
- **Stagnation point:** the point at the nose where the flow stops. See [Stagnation point](https://en.wikipedia.org/wiki/Stagnation_point).
- **Emissivity:** how well a surface radiates heat. See [Emissivity](https://en.wikipedia.org/wiki/Emissivity).
- **Stefan-Boltzmann law:** the heat that a hot surface radiates grows with the fourth power of its temperature. See [Stefan\u2013Boltzmann law](https://en.wikipedia.org/wiki/Stefan%E2%80%93Boltzmann_law).
- **Ablation:** a shield that loses material as it takes up heat. See [Ablation](https://en.wikipedia.org/wiki/Ablation).
- **Mach number:** the speed divided by the speed of sound. See [Mach number](https://en.wikipedia.org/wiki/Mach_number).
- **Saha equation:** the share of atoms that lose an electron in a hot gas. See [Saha ionization equation](https://en.wikipedia.org/wiki/Saha_ionization_equation).
- **Plasma frequency:** the frequency below which a plasma stops a radio wave. See [Plasma oscillation](https://en.wikipedia.org/wiki/Plasma_oscillation).
- **Debye length:** the distance over which electrons hide a charge. See [Debye length](https://en.wikipedia.org/wiki/Debye_length).
- **Refractive index:** how much a medium bends and slows a wave. See [Refractive index](https://en.wikipedia.org/wiki/Refractive_index).
- **Decibel (dB):** a log unit for the loss of a signal. See [Decibel](https://en.wikipedia.org/wiki/Decibel).
- **Dynamic pressure:** the pressure of moving air, `rho V^2 / 2`. See [Dynamic pressure](https://en.wikipedia.org/wiki/Dynamic_pressure).
- **Covariance matrix:** the table of the scatter of two or more values and how they move together. See [Covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix).

## How the parts fit together

![Map of the four function groups and the usual flow between them](../images/edl-call-map.svg)

![Entry angle of a body: a path that meets the local horizon, negative below it (illustration, not to scale)](../images/entry-angle.svg)

- `entry`: [`ballistic_coefficient`](#module-entry-ballistic-and-lifting-entry) feeds `ballistic_entry_speed` and `ballistic_peak_deceleration`. Use `integrate_entry` in place of the closed forms when gravity and the curve of the path matter.
- `entry` to `heating`: the speed and the density along the path are the inputs of `convective_heat_flux`. Then `radiative_equilibrium_temperature` turns the flux into a wall temperature, and `ablated_mass_per_area` turns a heat load into a mass.
- `entry` to `plasma`: the temperature and pressure behind the shock go to `ionization_fraction`, then `electron_density`, then `plasma_frequency` or `is_blacked_out`.
- `parachute`: `descent_rate` or `drag_area_for_rate` sizes the canopy, `canopy_diameter` gives its size, `opening_load` gives the shock at opening and `wind_drift` gives the drift. `landing_ellipse` turns a covariance into an ellipse.
- Plain call first. Use `_u` in place of it when inputs have a standard deviation, and `_propagate` when you need the gradient.

## Types

- `Measured<f64>`: a value and its standard deviation (`Measured::new`, `Measured::exact`).
- `Uncertain<f64>`: a result with `value`, `std_dev` and an optional `Warning`.
- `Field<T>` and `Unavailable`: one output of a function with more outputs, or the reason it is not available.
- `Propagated<T, N>`: an output and its gradient.
- `Budget<T>`: the parts `from_inputs`, `from_settings`, `scatter` and their `total`.
- `Error` and `UncertainError`: the plain error and the error of the forms with uncertainty.
- `linear_from_log10` and `log10_from_linear` change a number between log10 and linear form.
- `Settings`, `Constants` and `ConfigError`: see [settings](settings.md).

```rust
use ricemath_edl::{Measured, linear_from_log10};
let (value, low, high) = linear_from_log10(Measured::new(2.0, 0.1).unwrap());
assert!(low < value && value < high);
```

## Module `exact`

- `exact::fraction(num, den) -> Option<f64>`: the `f64` nearest to `num/den`; `None` when `den` is below 1 or a part is above 2^53 in size.

**How it fits:** Use `exact::fraction` to build a number from two integers before you pass it to any other function.

## Module `entry`: ballistic and lifting entry

This module computes the speed, the peak deceleration and the glide range of a body that enters an atmosphere, and it integrates the planar path. Students and engineers use it for a first estimate for a capsule, a probe or a sounding rocket. Units are SI; a flight path angle is negative below the horizon; the density is `rho_0 exp(-h/H)`.

| Function | What it gives |
|---|---|
| `ballistic_coefficient(mass, drag_coefficient, area)` | `m / (Cd A)` in kg/m^2 |
| `ballistic_entry_speed(entry_speed, entry_angle, density, scale_height, ballistic_coefficient)` | speed on a straight path, `V_E exp(rho H / (2 beta sin g_E))` |
| `ballistic_peak_deceleration(entry_speed, entry_angle, scale_height)` | `-V_E^2 sin g_E / (2 e H)` in m/s^2; `ballistic_peak_deceleration_g` in g (setting `standard_gravity`) |
| `ballistic_peak_density(...)`, `ballistic_peak_speed(entry_speed)` | density and speed (`V_E exp(-1/2)`) at the peak |
| `ballistic_peak_with_surface(...)` | the answer when the peak lies below the surface (`reached` is false) |
| `glide_speed(...)`, `glide_range(radius, gravity, speed, ld)` | equilibrium glide at a small angle |
| `entry_rates(state, ...)`, `integrate_entry(...)`, `entry_corridor(...)` | equations of motion, Runge-Kutta integration of order 4, corridor by bisection |

The Ada library (`ada/README.md`) has all functions of this module (the package is `Ricemath_Edl.Entry_Dynamics`), with `_With`, `_U` and `_Propagate` forms where they are listed here. The array calls (`_batch`) are not in Ada: use a loop.

The functions up to `glide_range` have the plain call first, then `_with` (only where a setting is used), `_u` and `_propagate`. `entry_rates`, `integrate_entry` and `entry_corridor` have the plain form only. To get an uncertainty for them, call the function for many draws of the inputs (each from its own distribution) and take the standard deviation of the results.

Worked example: peak deceleration of a ballistic entry at 11 km/s, angle -6.5 degrees, scale height 7200 m. The speed has a standard deviation of 100 m/s and the angle of 0.1 degree.

```rust
use ricemath_edl::{Measured, Settings, entry::*};
let deg = std::f64::consts::PI / 180.0;
let g = ballistic_peak_deceleration_g(11000.0, -6.5 * deg, 7200.0).unwrap();
assert!((g - 35.683).abs() < 1e-3);
let u = ballistic_peak_deceleration_g_u(
    &Settings::DEFAULT,
    Measured::new(11000.0, 100.0).unwrap(),
    Measured::new(-6.5 * deg, 0.1 * deg).unwrap(),
    Measured::exact(7200.0),
).unwrap();
// u.value is 35.68 g, u.std_dev is about 1.0 g.
assert!(u.std_dev > 0.9 && u.std_dev < 1.2);
```

The peak deceleration does not depend on the ballistic coefficient; the coefficient sets the height of the peak. The closed forms use a straight path and no gravity. `integrate_entry` keeps gravity and the curvature of the path. Its peaks are taken at the step points: use a small step. `entry_corridor` stops each bisection when the bracket is narrower than `tolerance`.

When not to use this: entry with strong changes of drag with Mach number, winds, three-dimensional paths or a certified safety analysis; use a trajectory program.

**How it fits:** Call `ballistic_coefficient` before `ballistic_entry_speed`. Use `integrate_entry` in place of the closed forms when gravity matters, and `entry_corridor` after it to find the limits of the angle. It uses [bisection](https://en.wikipedia.org/wiki/Bisection_method) and a [Runge-Kutta method](https://en.wikipedia.org/wiki/Runge%E2%80%93Kutta_methods). Pass the speed to [`convective_heat_flux`](#module-heating-stagnation-point-heating-wall-temperature-and-first-heat-shield-estimates).

## Module `heating`: stagnation-point heating, wall temperature and first heat shield estimates

These functions give the heat flux at the stagnation point of a blunt body, the temperature that a wall reaches when it radiates this heat away, and first estimates of the mass that an ablating shield loses. Use them in the first study of an entry, before a flow simulation. Units are SI.

| Function | What it computes |
|---|---|
| `convective_heat_flux(density, speed, nose_radius, &set)` | `k sqrt(rho/R_n) V^3` in W/m^2. Sets: `sutton_graves_mars` and `tr_r376_air`, `_n2`, `_o2`, `_h2`, `_he`, `_ne`, `_ar`, `_co2`, `_nh3`, `_ch4` |
| `convective_heat_flux_enthalpy(p_s, nose_radius, h_s, h_w, &set)` | the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`; `k = K / (2 sqrt(101325))` follows with `p_s = rho V^2`, `h_s = V^2/2`, `h_w = 0` (an approximation) |
| `mixture_coefficient(&[(set, mass_fraction)])` | `K` of a gas mixture from its base gases, `1/K^2 = sum c_i/K_i^2`; build a set with `ConvectiveSet::enthalpy` |
| `fay_riddell_heat_flux(rho_e, mu_e, rho_w, mu_w, h_e, h_w, h_dissociation, prandtl, lewis, velocity_gradient)` | Fay and Riddell 1958; `_with(&FAY_RIDDELL_1958, ...)` takes the set |
| `newtonian_velocity_gradient(nose_radius, p_e, p_inf, rho_e)` | `(1/R_n) sqrt(2 (p_e - p_inf)/rho_e)` in 1/s |
| `radiative_heat_flux_venus(density, speed, nose_radius)` | `a V^b rho^1.2 R_n^0.49`, two speed ranges; error outside 12000 m/s and nose radius 0.20 to 0.75 m. The two parts do not meet exactly at 10028 m/s (the step is about 0.02 %) |
| `radiative_equilibrium_temperature(heat_flux, emissivity)` | `(q/(eps sigma))^(1/4)` in K (setting `constants.stefan_boltzmann_constant`) |
| `ablated_mass_per_area(heat_load, q_star)`, `recession_depth(heat_load, q_star, density)` | `Q/q*` in kg/m^2 and `Q/(q* rho)` in m |
| `shock_standoff_ratio(mach, a, b)` | `a exp(b/M^2)`, Mach above 1; `a` and `b` have no default |

Each function with a calibration set has the forms `_u` and `_propagate` with the set as first argument; `radiative_equilibrium_temperature` has `_with` and takes the settings. The plain call comes first. The other functions have `_u` and `_propagate` without a set. The relation of Tauber and Sutton for Earth and Mars is not in the library: its table was not read (see `docs/expansion/stagnation-heating-rs.md`).

The Ada library (`ada/README.md`) has all functions of this module except the array calls; a set is chosen by its key. The array calls (`_batch`) are not in Ada: use a loop.

Worked example (`examples/heating.rs`): a capsule with a nose radius of 0.8 m flies at 5000 m/s in air of density 2e-3 kg/m^3 on Mars. The density has a standard deviation of 10 %, the speed of 50 m/s and the radius of 0.01 m.

```rust
use ricemath_edl::{Measured, heating::*};
let q = convective_heat_flux(2.0e-3, 5000.0, 0.8, &SUTTON_GRAVES_MARS).unwrap();
assert!((q - 1.14375e6).abs() < 1.0);
let u = convective_heat_flux_u(
    &SUTTON_GRAVES_MARS,
    Measured::new(2.0e-3, 2.0e-4).unwrap(),
    Measured::new(5000.0, 50.0).unwrap(),
    Measured::new(0.8, 0.01).unwrap(),
).unwrap();
// u.value is 1.144e6 W/m^2 and u.std_dev is about 6.7e4 W/m^2 (6 %).
assert!(u.std_dev > 6.5e4 && u.std_dev < 6.9e4);
```

The wall temperature for this flux and an emissivity of 0.85 (standard deviation 0.05) is 2207 K with a standard deviation of 46 K.

When not to use this: the design of a heat shield. The relations are for one point, a cold wall and gas in equilibrium; use flow simulation and material tests.

**How it fits:** Call [`ballistic_entry_speed`](#module-entry-ballistic-and-lifting-entry) or `integrate_entry` first, to get the speed at a height. Then call `convective_heat_flux`, then `radiative_equilibrium_temperature` for the wall. Use `mixture_coefficient` in place of one gas set for a gas mixture.

## Module `plasma`: ionization, plasma quantities and radio blackout

This module computes how many free electrons a hot gas has and what they do to a radio wave: the plasma frequency, the density at which a wave of a given frequency is stopped, the Debye length, the refractive index and the loss of a wave in a layer. It is for a first check of whether a radio link (for example GPS L1 at 1575.42 MHz) can pass a plasma layer.

Units are SI; the ionization energy is in eV (`ionization_energy_ev`) and an attenuation is in dB. Each function has the forms `name`, `name_with`, `name_u` and `name_propagate`; `is_blacked_out` returns a flag and has `name` and `name_with` only. `plasma_refractive_index` has two outputs: its plain form returns `(real, imaginary)`, its `_u` form returns two `Uncertain` values and its `_propagate` form returns two `Propagated` values. All functions use the setting `vacuum_permittivity` and the constants `elementary_charge`, `electron_mass`, `boltzmann_constant`, `planck_constant` and `speed_of_light` as they need.

| Function | Result |
|---|---|
| `ionization_fraction(temperature, pressure, ionization_energy_ev, partition_ratio)` | Saha fraction `x` for one kind of atom that loses one electron (no unit) |
| `electron_density(temperature, pressure, ionization_energy_ev, partition_ratio)` | `x/(1+x) p/(k T)` in 1/m^3. Air is a mixture and its electrons at entry come mostly from N + O -> NO+ + e, so the value is an order of magnitude for air |
| `plasma_frequency(electron_density)` | Hz |
| `critical_electron_density(frequency)` | 1/m^3, the inverse of the plasma frequency |
| `debye_length(temperature, electron_density)` | m, electrons only |
| `plasma_refractive_index(electron_density, frequency, collision_frequency)` | `(re, im)` of a cold plasma without a magnetic field; the index is 1 for density 0 |
| `plasma_attenuation_db_per_m(electron_density, frequency, collision_frequency)` | dB/m; 0 above the plasma frequency without collisions |
| `layer_attenuation_db(electron_density, frequency, collision_frequency, thickness)` | dB for a layer of constant density, with no reflection at the edges |
| `is_blacked_out(electron_density, frequency)` | true when the frequency is below the plasma frequency |

Valid range: temperatures, pressures, energies, ratios and frequencies above 0; densities, collision frequencies and thickness at least 0. Errors: `OutOfRange`, `NotFinite`, `BadSetting`. The common bands are examples, not settings: GPS L1 1575.42 MHz, GPS L2 1227.60 MHz, S band about 2.2 GHz.

```rust
use ricemath_edl::{Measured, Settings, plasma::*};

let f = plasma_frequency(1e18).unwrap();
assert!((f / 8.978662811e9 - 1.0).abs() < 1e-9);
// A density of 1e18 1/m^3 with 5 % standard deviation.
let u = plasma_frequency_u(&Settings::DEFAULT, Measured::new(1e18, 5e16).unwrap()).unwrap();
// u.value is 8.979e9 Hz and u.std_dev is about 2.2e8 Hz (2.5 %: half of the relative error of the density).
assert!((u.std_dev / u.value - 0.025).abs() < 1e-3);
// GPS L1 is stopped by a layer with more than 3.08e16 1/m^3.
assert!(is_blacked_out(1e17, 1575.42e6).unwrap());
```

When not to use this: a prediction of the blackout of a real vehicle. That needs the flow field with chemistry. A magnetic field and edges with reflection are left out.

**How it fits:** Call `ionization_fraction` before `electron_density`, and `electron_density` before `plasma_frequency` and `is_blacked_out`. The [Saha ionization equation](https://en.wikipedia.org/wiki/Saha_ionization_equation) sets the fraction. The temperature of the gas comes from your flow model, not from [`convective_heat_flux`](#module-heating-stagnation-point-heating-wall-temperature-and-first-heat-shield-estimates).

## Module `parachute`

This module computes how fast a parachute descends, how large the canopy is, how long it takes to fill, how large the load at opening is and how far the wind carries the load. A designer of a small recovery system or a student of descent and landing needs these numbers for a first estimate.

| Function | Result |
|---|---|
| `descent_rate(mass, gravity, density, drag_area)` | `sqrt(2 m g / (rho CdS))` in m/s |
| `drag_area_for_rate(mass, gravity, density, rate)` | `2 m g / (rho v^2)` in m^2 |
| `canopy_diameter(drag_area, drag_coefficient)` | `sqrt(4 CdS / (pi Cd))` in m |
| `filling_time(fill_constant, nominal_diameter, speed)` | `n D_0 / V` in s. The fill constant `n` depends on the canopy and has no default: take it from the data of the maker, from drop tests or from a handbook (Knacke, NWC TP 6575) |
| `opening_load(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor)` | `q CdS C_x X_1` in N. `C_x` and `X_1` have no default; `X_1` is above 0 and at most 1 |
| `opening_load_g(...)` and `opening_load_g_with(settings, ...)` | the same load in g for a mass (setting `standard_gravity`) |
| `within_deployment_limits(mach, dynamic_pressure, limits)` | the limits of the caller (`DeploymentLimits`); the answer says which limit is passed. The library ships no record of limits |
| `wind_drift(layer_heights, descent_rates, wind_east, wind_north)` | east and north drift in m and the time in s: the sum of `u_i dz_i / v_i`. Slices of equal length. `wind_drift_u` also takes standard deviations and gives the 2 by 2 covariance |
| `landing_ellipse(covariance, k)` | half axes, angle and the share inside, `1 - exp(-k^2/2)` |

The Ada library (`ada/README.md`) has all functions of this module, with `_With`, `_U` and `_Propagate` forms. The array calls (`_batch`) are not in Ada: use a loop.

Each function except the last three has `name_u` and `name_propagate` forms. Valid range: all numbers above 0 except winds. Errors: `OutOfRange`, `NotFinite`, `BadSetting`, `BadStdDev`. The opening ballistic parameter is not in this version (see `docs/expansion/parachute-and-descent-rs.md`).

```rust
use ricemath_edl::{Measured, parachute::*};

// A 100 kg load under a canopy with CdS = 0.8 * 50 m^2 at sea level density.
let v = descent_rate(100.0, 9.80665, 1.225, 40.0).unwrap();
assert!((v - 6.3267007877).abs() < 1e-9);
// With 5 % standard deviation of the drag area the rate has 2.5 %.
let u = descent_rate_u(Measured::exact(100.0), Measured::exact(9.80665), Measured::exact(1.225),
    Measured::new(40.0, 2.0).unwrap()).unwrap();
assert!((u.std_dev / u.value - 0.025).abs() < 1e-9);
```

When not to use this: a parachute that carries a person, or any jump. Use the data of the maker, drop tests and the rules of the authority.

**How it fits:** Call `descent_rate` before `canopy_diameter` and `filling_time`, and `filling_time` before `opening_load`. Use `drag_area_for_rate` in place of `descent_rate` when the target rate is known. Call `wind_drift` before `landing_ellipse`. Use [`plasma_frequency`](#module-plasma-ionization-plasma-quantities-and-radio-blackout) only when you also study radio.

## Java

The package `com.ricemath.edl` has each function with an uncertain form as a static method of `Edl`: `Edl.plasmaFrequency(density)` gives a `double`, `Edl.plasmaFrequencyU(Measured)` gives an `Uncertain`. The inputs, units and results are those of this page; `java/README.md` lists them.

Java also has eight native array methods: `ballisticEntrySpeedBatch`, `convectiveHeatFluxBatch`,
`canopyDiameterBatch`, `descentRateBatch`, `dragAreaForRateBatch`, `fillingTimeBatch`,
`plasmaAttenuationDbPerMBatch` and `plasmaFrequencyBatch`. Each takes one `double[]` per scalar input
and returns a new `double[]` with the same result bits as the scalar calls. Arrays must have equal
lengths; empty inputs give an empty result. The overload with `Options` supplies plasma settings or
the required convective heating calibration key. See [Java batch calls](../../java/README.md#functions-with-arrays-and-records)
for errors and input order.

## Go

The Go library (`go/`) has the modules `plasma` and `parachute` with the forms `Name` and `NameWith` (PascalCase names), and the modules `heating` and `entry` with the forms `Name`, `NameWith` (where the Rust function has one), `NameU` and `NamePropagate` (where the Rust function has them). The uncertain forms of `plasma` and `parachute` are open. The array calls are `BallisticEntrySpeedBatch`, `ConvectiveHeatFluxBatch`, `PlasmaAttenuationDbPerMBatch`, `PlasmaFrequencyBatch`, `DescentRateBatch`, `DragAreaForRateBatch`, `CanopyDiameterBatch` and `FillingTimeBatch`. They take slices and write into the caller's output slice; see [Go batch calls](../../go/README.md#batch-calls) for signatures and errors.

## Batch calls

Module `batch`: one slice for each input, a result slice of the caller, no memory allocation. Each element has the same bits as the plain function. A wrong length gives `BatchError::LengthMismatch`; an element with an invalid input gets NaN and the call returns its index and the error of the plain function.

- `ballistic_entry_speed_batch(entry_speed: &[f64], entry_angle: &[f64], density: &[f64], scale_height: &[f64], ballistic_coefficient: &[f64], out: &mut [f64])`
- `convective_heat_flux_batch(set: &ConvectiveSet, density: &[f64], speed: &[f64], nose_radius: &[f64], out: &mut [f64])`
- `plasma_attenuation_db_per_m_batch(settings: &Settings, electron_density: &[f64], frequency: &[f64], collision_frequency: &[f64], out: &mut [f64])`
- `plasma_frequency_batch(settings: &Settings, electron_density: &[f64], out: &mut [f64])`
- `descent_rate_batch(mass: &[f64], gravity: &[f64], density: &[f64], drag_area: &[f64], out: &mut [f64])`
- `drag_area_for_rate_batch(mass: &[f64], gravity: &[f64], density: &[f64], rate: &[f64], out: &mut [f64])`
- `canopy_diameter_batch(drag_area: &[f64], drag_coefficient: &[f64], out: &mut [f64])`
- `filling_time_batch(fill_constant: &[f64], nominal_diameter: &[f64], speed: &[f64], out: &mut [f64])`

```
use ricemath_edl::batch::descent_rate_batch;

let mut out = [0.0; 2];
let r = descent_rate_batch(&[100.0, 100.0], &[9.80665; 2], &[1.225, 0.6], &[40.0; 2], &mut out);
assert_eq!(r, Ok(None));
assert!((out[0] - 6.3267007877).abs() < 1e-9 && out[1] > out[0]);
```

`batch_kernel()` names the kernel (`"scalar"`). The choice of functions is in docs/benchmarks.md.

## C library: calls with uncertainty

Each row of the table in `tools/gen_capi.py` gives two exports, `rm_edl_<module>_<function>_u` and `rm_edl_<module>_<function>_propagate`; `capi/src/forms.rs` is written from it. A function with the settings takes the settings block first; a function with a calibration set takes the set key (pointer and length) first.

- `_u`: `inputs` is an array of `RmEdlMeasured` in the order of the plain call; `out` gets an `RmEdlUncertain`.
- `_propagate`: `values` and `std_devs` are arrays of doubles; `correlation` is an n by n matrix, row by row, or null; `out` gets the result and `gradient` gets n doubles. `plasma_refractive_index` has two outputs: `out` is an array of 2 and `gradient` has 2n doubles (real part first).
- A warning is a field of `RmEdlUncertain` (`warning_kind`, `warning_input`). An error leaves the outputs unchanged; `RM_EDL_UNAVAILABLE` has its reason in the detail struct.
- Open: `parachute::wind_drift_u` (slices in, covariance out) and the `_budget` forms (the crate has none yet).

## Excel (Office.js)

The package `excel/` has each function of the modules `entry`, `heating`, `plasma` and `parachute` that takes and gives numbers, as `RICEMATH.EDL.<MODULE>_<NAME>` in capitals (for example `RICEMATH.EDL.PARACHUTE_DESCENT_RATE`), with the same inputs and results as above. The ending `_U` takes a standard deviation for each input and gives value, std_dev and note; the ending `_PROPAGATE` also takes a correlation and gives the gradient. The page `excel/README.md` lists each function.

## Excel

The add-in in `excel-xll/` has these functions as `RM_EDL_<MODULE>_<NAME>` (for example `RM_EDL_PARACHUTE_DESCENT_RATE`) and the uncertain forms as `RM_EDL_<MODULE>_<NAME>_U`. See `excel-xll/README.md`.

## C#

Each function above (with the plain form, the uncertain form with `Measured`, and the array form) is a static method of `Edl` in the assembly `Ricemath.Edl`; see `csharp/README.md`.

## COBOL

Each function of the C header is a `CALL "rm_edl_<module>_<name>"` in COBOL, with the same inputs and units. See `cobol/README.md`.

## MATLAB and GNU Octave

The package `ricemath.edl` in `matlab/` has the functions of this page that take numbers, with the same names and argument names. Arrays work element by element. With two outputs the second is the uncertain result. See `matlab/README.md` for each function with its inputs and units. Record calls for mixtures, deployment limits, wind drift and landing ellipses, and the logical blackout check, are also available; the README lists their fields.

## Other languages

The functions of this page are also in Python (`python/README.md`), JavaScript (`wasm/js/README.md`) and Perl (`perl/README.md`, package `Math::RiceMath::Edl`), with the same names, units and errors.
Perl also has eight array calls (`ballistic_entry_speed_batch`, `convective_heat_flux_batch`,
`canopy_diameter_batch`, `descent_rate_batch`, `drag_area_for_rate_batch`, `filling_time_batch`,
`plasma_attenuation_db_per_m_batch`, `plasma_frequency_batch`) and the record or flag calls
`mixture_coefficient`, `within_deployment_limits`, `wind_drift`, `landing_ellipse` and
`is_blacked_out`. Their argument and result forms are in [the Perl page](../../perl/README.md#arrays-and-records).

Fortran: scalar functions use the same name for plain and `measured` inputs in `ricemath_edl`. The eight `_batch` subroutines, `mixture_coefficient`, `within_deployment_limits`, `wind_drift` and `landing_ellipse` use plain inputs. See [Fortran functions](../../fortran/README.md#functions) for their signatures and result types.

Python also exposes `mixture_coefficient(components)`, `within_deployment_limits(mach, dynamic_pressure, limits)`,
`wind_drift(layer_heights, descent_rates, wind_east, wind_north)`, `landing_ellipse(covariance, k)` and
`is_blacked_out(electron_density, frequency, settings=...)`. See [Python records and arrays](../../python/README.md#records-and-arrays)
for their result fields and units. The `settings=` argument selects the blackout C `_with` form.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
