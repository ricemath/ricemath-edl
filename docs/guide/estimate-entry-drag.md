# Estimate entry drag

Use `ballistic_coefficient` to express mass divided by drag coefficient and reference area.
The result is the ballistic coefficient in kg/m^2.
Use it as an input to the entry speed and deceleration formulas.

<!-- oracle-example -->
## Rust

```rust
use ricemath_edl::entry::ballistic_coefficient;

fn main() {
    // Mass in kg, drag coefficient without units, reference area in m^2.
    let value = ballistic_coefficient(1000.0, 1.2, 3.5).unwrap();
    println!("{value:.4} kg/m^2");
}
```

```text
238.0952 kg/m^2
```

## Python

```python
import pyrmathedl as edl
value = edl.ballistic_coefficient(1000.0, 1.2, 3.5)
print(f"{value:.4f} kg/m^2")
```

```text
238.0952 kg/m^2
```
<!-- /oracle-example -->

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `mass` | kg | Finite, above 0 | `OutOfRange` |
| `drag_coefficient` | 1 | Finite, above 0 | `OutOfRange` |
| `area` | m^2 | Finite, above 0 | `OutOfRange` |

## Errors and pitfalls

Rust returns an error; Python raises `EdlError`.
For `OutOfRange`, check the named input, including NaN and infinity.
For `NotFinite`, check the size of the inputs and the intermediate products.
Use `f64`; the library has no `f32` calls.
Use reference area, with the same convention as the drag coefficient.
A zero mass, coefficient or area is refused.
The coefficient alone does not give a drag force or a trajectory.
Entry calls take angles in radians, negative below the horizon.

See [ballistic coefficient and entry functions](../pages/functions.md#module-entry-ballistic-and-lifting-entry),
[the specification](../../spec/functions/ballistic_coefficient.yaml),
[uncertainty](numbers-with-an-uncertainty.md) and [all guides](index.md).
