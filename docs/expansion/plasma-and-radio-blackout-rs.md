# Expansion note: plasma and radio blackout

## New signatures (module `plasma`, all `Result<_, Error>` unless said)

- `ionization_fraction(temperature, pressure, ionization_energy_ev, partition_ratio) -> f64`
- `electron_density(temperature, pressure, ionization_energy_ev, partition_ratio) -> f64`
- `plasma_frequency(electron_density) -> f64` (Hz)
- `critical_electron_density(frequency) -> f64` (1/m^3)
- `debye_length(temperature, electron_density) -> f64` (m)
- `plasma_refractive_index(electron_density, frequency, collision_frequency) -> (f64, f64)` (real, imaginary)
- `plasma_attenuation_db_per_m(electron_density, frequency, collision_frequency) -> f64`
- `layer_attenuation_db(electron_density, frequency, collision_frequency, thickness) -> f64`
- `is_blacked_out(electron_density, frequency) -> bool`

Each function except the last has `_with`, `_u` and `_propagate` forms. `is_blacked_out` has `_with` only (its result is a flag). The two outputs of `plasma_refractive_index` give a pair of `Uncertain` values in `_u` and an array of two `Propagated` values in `_propagate`.

New setting: `vacuum_permittivity` (8.8541878188e-12 F/m, sd 0.0000000014e-12, above 0), with its entry in the table of keys and its line in `spec/settings.tsv`. The parser is unchanged.

## Method and sources

All equations are derived again from the definitions (Saha equation for one kind of atom, cold plasma dispersion relation, Debye length). Citation: derived from the definition; read: none; locator: missing. No calibration set and no fitted number is used. The Saha equation is evaluated as `ln A`, with `x = exp(t/2)/sqrt(1+exp(t))` for `t < 0`, so a low temperature gives a small number (about 1e-122 at 300 K) and not 0. The imaginary part of the index is computed as a quotient (`Im eps / (2 Re n)`), so it keeps its digits where `Re n` is near 1.

## Measured accuracy

Fixtures are from `tools/oracle/plasma.py` (mpmath, 50 digits, written from the equations, no shared code). `tests/plasma.rs` compares values (relative 1e-12), every partial derivative of every `_propagate` form (relative 1e-9) and the partial derivatives with respect to each setting (relative 1e-9). A Monte Carlo test with a fixed seed (20000 draws) agrees with the first-order standard deviation of three functions within 3 %, one of them with correlated inputs. The numbers of the task text are reproduced to 1e-11 relative.

## Left out, with the reason

- A magnetic field, edges with reflection, and collision frequencies from the gas state: the task asks for a cold plasma without a field and a layer of constant density; a collision frequency is an input.
- The value of `electron_density` is for one kind of atom; for air it is an order of magnitude only (the electrons at entry come from N + O -> NO+ + e).
- At the cut-off without collisions (`eps = 0`) the derivative of the index is not finite; the `_u` form returns `Unavailable` there when an input has a standard deviation above 0. The same holds for `plasma_frequency` at density 0.
- Batch forms: the batch tasks write them.
