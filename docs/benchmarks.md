# Batch calls and SIMD candidates

Part 1 of the batch work: the batch calls with the scalar kernel (`ricemath_edl::batch`, `batch_kernel()` is `"scalar"`).
No time was measured in this part, so this page has no timing numbers. Part 4 measures and writes them here.

## Choice of functions for each candidate of PLAN.md

| Candidate of PLAN.md | Chosen batch calls | Left out, with the reason |
|---|---|---|
| Velocity on an array of densities | `ballistic_entry_speed_batch` | `glide_speed`: its inputs are 6 values and a catalogue row rarely varies them; kept for a later task. |
| Deceleration on an array of densities | none | `ballistic_peak_deceleration(_g)`: the result is one peak value for a trajectory, not a value for each density. `entry_rates` returns a struct of rates for one state; a table of states needs a struct slice, which is a different signature. Open. |
| Heat flux on an array of densities | `convective_heat_flux_batch` | `convective_heat_flux_enthalpy`, `fay_riddell_heat_flux`, `radiative_heat_flux_venus`: the same pattern, but each needs more inputs or another set type. Open, no new reason. |
| Attenuation on an array of electron densities | `plasma_attenuation_db_per_m_batch`, `plasma_frequency_batch` | `layer_attenuation_db`, `plasma_refractive_index`: a second step on top of the chosen functions. |
| Descent rate on an array of densities | `descent_rate_batch`, `drag_area_for_rate_batch`, `canopy_diameter_batch`, `filling_time_batch` | `opening_load(_g)`: one product of four inputs, no gain over a loop in the caller. `wind_drift` already takes slices. |

Eight functions are chosen. Each takes `&Settings` or `&ConvectiveSet` when the plain function does. The `_u` and `_propagate`
forms have no batch call.

## SIMD candidates (parts 2 and 3)

A function is a candidate when its main work is a fixed sequence of add, subtract, multiply, divide and square root.

| Batch call | Candidate | Reason |
|---|---|---|
| `descent_rate_batch` | yes | multiply, divide, `sqrt` |
| `drag_area_for_rate_batch` | yes | multiply and divide only |
| `canopy_diameter_batch` | yes | multiply, divide, `sqrt` |
| `filling_time_batch` | yes | multiply and divide only |
| `plasma_frequency_batch` | yes, if the setting use is a fixed sequence | `sqrt` of a product of settings and the density; the first step is a check of each element |
| `plasma_attenuation_db_per_m_batch` | no | the time is in a refractive index step with `sqrt` of sums and a `log10` factor; mixed with checks per element |
| `ballistic_entry_speed_batch` | no | the time is in `exp` and `sin` |
| `convective_heat_flux_batch` | no | the time is in `pow` |

A SIMD kernel keeps the rules of the scalar function: no fused multiply-add, no reordered sum, the same operation order in
each lane. A gain is not yet measured: whether a vector kernel gives a gain is the open question of part 4. A function with one or two `libm` calls for each element gives no gain.
