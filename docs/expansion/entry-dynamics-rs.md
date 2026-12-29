# Entry dynamics (Rust): expansion note

## New signatures (`src/entry.rs`)

- `ballistic_coefficient(mass, drag_coefficient, area)`, `ballistic_entry_speed(entry_speed, entry_angle, density, scale_height, ballistic_coefficient)`, `ballistic_peak_deceleration(entry_speed, entry_angle, scale_height)`, `ballistic_peak_density(ballistic_coefficient, entry_angle, scale_height)`, `ballistic_peak_speed(entry_speed)`, `glide_speed(radius, gravity, density, ballistic_coefficient, ld, bank)`, `glide_range(radius, gravity, speed, ld)`: each with `_u` and `_propagate`. These use no setting, so they have no `_with` form and the other forms take no `settings`.
- `ballistic_peak_deceleration_g`, `_g_with`, `_g_u`, `_g_propagate`: use the setting `standard_gravity` (new field of `Settings`, key `standard_gravity`, line of `spec/settings.tsv`).
- `ballistic_peak_with_surface(...) -> BallisticPeak`: the answer when the peak density is above the surface density. Plain form only.
- `entry_rates(state, density, ballistic_coefficient, ld, bank, mu)`, `integrate_entry(model, start, step, max_steps, top_height, store_every, path) -> EntryOutcome` (types `EntryModel`, `EndReason`), `entry_corridor(model, search) -> Corridor` (type `CorridorSearch`). Plain form only, as the task text says; sample the inputs for an uncertainty.

## Measured accuracy

- Values equal the 50-digit generator `tools/oracle/entry_dynamics.py` to 1e-12 (relative); each derivative of a `_propagate` form to 1e-9 (`tests/entry_dynamics.rs`).
- Peak deceleration 35.68342044 g for V_E = 11000 m/s, angle -6.5 degrees, H = 7200 m; the speed at the peak over V_E is 0.6065306597; glide range 3420355.12677 m. The maximum of `rho V^2/(2 beta)` over a grid of density agrees to 2e-4 (grid step) for beta of 50, 300 and 4000.
- The integrator, with gravity small and a flat planet, agrees with `ballistic_entry_speed` to 1e-4. Halving the step changes the end speed by a ratio near 16 (order 4). With no air, energy and angular momentum stay to 1e-9 over 3000 steps of 1 s.
- Peaks of `integrate_entry` are taken at the step points (no interpolation), so the error is of the order of the step squared; the end state of a ground hit is the first step point at or below the surface.
- `entry_corridor` returns angles within `tolerance` (rad) of the limit of the integrator, on the safe side. A Monte Carlo check with a fixed seed (3 functions, one with correlated inputs) agrees with the propagated standard deviation to 3 %.

## Left out, and open

- The printed forms in the three fetched reports were not compared number by number: the derived forms follow the equations of the task text, and each function cites its method with `read: none` and `locator: missing`. No calibration set is shipped and no fitted number is used. Open: a later task reads the reports and adds locators; when a printed form differs from the form here, both forms go into this note.
- No `Unavailable` result has a test: the gradients are finite on the whole range, so the case does not occur; the code returns `Unavailable` for a gradient that is not finite.
- `ballistic_peak_with_surface`, `entry_rates`, `integrate_entry` and `entry_corridor` have no `_u` and `_propagate` forms.
