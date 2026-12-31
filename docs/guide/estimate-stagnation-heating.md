# Estimate stagnation heating

Use `convective_heat_flux` to estimate heat flow per area at the front stagnation point.
Give the gas density, speed and nose radius.
Choose a calibration for the gas; this example uses the Mars set.

<!-- oracle-example -->
## Rust

```rust
use ricemath_edl::heating::{convective_heat_flux, SUTTON_GRAVES_MARS};

fn main() {
    // Density in kg/m^3, speed in m/s, nose radius in m.
    let value = convective_heat_flux(0.0001, 5000.0, 1.0, &SUTTON_GRAVES_MARS).unwrap();
    println!("{value:.4} W/m^2");
}
```

```text
228750.0000 W/m^2
```

## Python

```python
import pyrmathedl as edl
value = edl.convective_heat_flux(0.0001, 5000.0, 1.0, calibration="sutton_graves_mars")
print(f"{value:.4f} W/m^2")
```

```text
228750.0000 W/m^2
```
<!-- /oracle-example -->

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `density` | kg/m^3 | Finite, above 0 | `OutOfRange` |
| `speed` | m/s | Finite, above 0 | `OutOfRange` |
| `nose_radius` | m | Finite, above 0 | `OutOfRange` |
| `set` (Python: `calibration`) | 1 | Valid convective set | See errors below |

## Errors and pitfalls

Rust returns an error; Python raises `EdlError`.
For `OutOfRange`, check each input, including zero, NaN and infinity.
For `NotFinite`, check for overflow in the calculation.
For `BadSetting`, check the calibration coefficient and its standard deviation.
Python rejects an unknown calibration key with `EdlError`.
Use `f64`; there is no `f32` call.
Speed is in m/s, not km/s.
The relation assumes a cold wall and gas in equilibrium.
It estimates one point, not total heat or radiative heating.
The plain call does not report calibration range warnings; use the `_u` form to get them.
An enthalpy set converted to the speed form adds an approximation.

See [heating functions](../pages/functions.md#module-heating-stagnation-point-heating-wall-temperature-and-first-heat-shield-estimates),
[the specification](../../spec/functions/convective_heat_flux.yaml),
[calibrations](../pages/calibrations.md), [uncertainty](numbers-with-an-uncertainty.md)
and [all guides](index.md).
