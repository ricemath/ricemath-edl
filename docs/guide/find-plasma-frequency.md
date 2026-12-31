# Find plasma frequency

Use `plasma_frequency` to find the electron plasma frequency in Hz.
Give the number of electrons per cubic metre.
For a radio blackout estimate, compare with the carrier through `is_blacked_out`.

<!-- oracle-example -->
## Rust

```rust
use ricemath_edl::plasma::plasma_frequency;

fn main() {
    // Electron number density in 1/m^3.
    let value = plasma_frequency(1e+18).unwrap();
    println!("{value:.4} Hz");
}
```

```text
8978662811.3342 Hz
```

## Python

```python
import pyrmathedl as edl
value = edl.plasma_frequency(1e+18)
print(f"{value:.4f} Hz")
```

```text
8978662811.3342 Hz
```
<!-- /oracle-example -->

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `electron_density` | 1/m^3 | Finite, at least 0 | `OutOfRange` |

## Errors and pitfalls

Rust returns an error; Python raises `EdlError`.
For `OutOfRange`, check for a negative value, NaN or infinity.
For `NotFinite`, check for overflow in the calculation.
For `BadSetting` in a call with settings, restore valid positive physical constants.
The plain call uses the default constants.
Use `f64`; the library has no `f32` calls.
Frequency is in Hz, not angular frequency in rad/s.
Number density is not mass density in kg/m^3.
Zero density gives zero frequency in the plain call.
At zero density, uncertainty in density needs a derivative that is not finite.
The `_u` form then returns `Unavailable` when that standard deviation is positive.
This frequency alone does not give attenuation through a collisional layer.

See [plasma and blackout functions](../pages/functions.md#module-plasma-ionization-plasma-quantities-and-radio-blackout),
[the specification](../../spec/functions/plasma_frequency.yaml),
[settings](../pages/settings.md), [uncertainty](numbers-with-an-uncertainty.md)
and [all guides](index.md).
