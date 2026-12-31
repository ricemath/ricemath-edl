# Worked examples

Each example gives one task, its numbers, the code in Rust and in Python, and the printed result.

<!-- user-page -->

## Peak deceleration of a capsule on entry

A capsule enters the air at 11000 m/s. Its flight path angle is -6.5 degrees. The air density falls with a scale height of 7200 m.

```rust
use ricemath_edl::entry::ballistic_peak_deceleration_g;

let g = ballistic_peak_deceleration_g(11000.0, (-6.5_f64).to_radians(), 7200.0)?;
println!("peak deceleration: {g:.2} g");
```

```python
import math
import pyrmathedl as edl

g = edl.ballistic_peak_deceleration_g(11000.0, math.radians(-6.5), 7200.0)
print(f"peak deceleration: {g:.2f} g")
```

```text
peak deceleration: 35.68 g
```

The capsule slows at 35.68 times the surface gravity at its peak. The structure and the load must hold that force.

## Descent rate under a parachute

A probe of 100 kg hangs under a parachute. The drag area is 40 m^2. The air density is 1.225 kg/m^3, and the gravity is 9.80665 m/s^2.

```rust
use ricemath_edl::parachute::descent_rate;

let rate = descent_rate(100.0, 9.80665, 1.225, 40.0)?;
println!("descent rate: {rate:.2} m/s");
```

```python
import pyrmathedl as edl

rate = edl.descent_rate(100.0, 9.80665, 1.225, 40.0)
print(f"descent rate: {rate:.2f} m/s")
```

```text
descent rate: 6.33 m/s
```

The probe lands at 6.33 m/s. The landing system must absorb that speed.

## Radio blackout in a plasma layer

A plasma layer holds 1e17 electrons per m^3. A radio link works at 2.2875 GHz (2.2875e9 Hz). The plasma frequency is the frequency at which the plasma reflects the wave.

```rust
use ricemath_edl::plasma::{critical_electron_density, plasma_frequency};

let n = 1e17;
let link = 2.2875e9;
let f_plasma = plasma_frequency(n)?;
println!("plasma frequency: {:.2} GHz", f_plasma / 1e9);
let n_critical = critical_electron_density(link)?;
println!("critical electron density: {:.2}e16 per m^3", n_critical / 1e16);
```

```python
import pyrmathedl as edl

n = 1e17
link = 2.2875e9
f_plasma = edl.plasma_frequency(n)
print(f"plasma frequency: {f_plasma / 1e9:.2f} GHz")
n_critical = edl.critical_electron_density(link)
print(f"critical electron density: {n_critical / 1e16:.2f}e16 per m^3")
```

```text
plasma frequency: 2.84 GHz
critical electron density: 6.49e16 per m^3
```

The layer holds more electrons than the critical density. The wave at 2.2875 GHz is reflected, and the link fails while the layer lasts.
