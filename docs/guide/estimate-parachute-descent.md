# Estimate parachute descent

Use `descent_rate` to estimate the steady downward speed under a parachute.
Give mass, local gravity, air density and drag area.
The result is a positive speed in m/s.

<!-- oracle-example -->
## Rust

```rust
use ricemath_edl::parachute::descent_rate;

fn main() {
    // Mass in kg, gravity in m/s^2, density in kg/m^3, drag area in m^2.
    let value = descent_rate(100.0, 9.80665, 1.225, 40.0).unwrap();
    println!("{value:.4} m/s");
}
```

```text
6.3267 m/s
```

## Python

```python
import pyrmathedl as edl
value = edl.descent_rate(100.0, 9.80665, 1.225, 40.0)
print(f"{value:.4f} m/s")
```

```text
6.3267 m/s
```
<!-- /oracle-example -->

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `mass` | kg | Finite, above 0 | `OutOfRange` |
| `gravity` | m/s^2 | Finite, above 0 | `OutOfRange` |
| `density` | kg/m^3 | Finite, above 0 | `OutOfRange` |
| `drag_area` | m^2 | Finite, above 0 | `OutOfRange` |

## Errors and pitfalls

Rust returns an error; Python raises `EdlError`.
For `OutOfRange`, check the named input, including zero, NaN and infinity.
For `NotFinite`, check for overflow in products or division.
Use `f64`; the library has no `f32` calls.
Drag area is drag coefficient times canopy reference area, not diameter.
Gravity is an acceleration, not a mass or a multiple of standard gravity.
Zero density is refused; this balance needs air drag.
This is a steady speed, not the speed during canopy opening.
Use `drag_area_for_rate` for the reverse question, then `canopy_diameter` for size.

See [parachute functions](../pages/functions.md#module-parachute),
[the specification](../../spec/functions/descent_rate.yaml),
[uncertainty](numbers-with-an-uncertainty.md) and [all guides](index.md).
