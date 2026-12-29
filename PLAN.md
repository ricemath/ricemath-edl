# ricemath-edl plan

## Purpose

This library holds the short formulas for the way from orbit to the ground: ballistic and lifting entry, peak deceleration, stagnation-point heating, heat shield estimates, plasma and radio blackout, parachute size and opening load, and wind drift.

Users: students and engineers who make a first estimate for a capsule, a probe, a high-altitude balloon or a sounding rocket, and teachers who show the physics in a browser.

## The rule of the design

A function holds only the form of a formula. Each number that a paper measured, fitted or chose is data: a physical constant, a choice, or a calibration set (the fitted coefficients of one relation from one paper, with a key). The user sets a number in one of three ways: an attribute of the `Settings` record, a section `edl:` of a `.yml` file, or a `RICEMATH_EDL_*` line of a `.env` file or the environment. `spec/settings.md` is the full rule.

Each number is measured (a value and a standard deviation) or exact. Each function has a plain call for a novice and calls that give the standard deviation of the result. An estimate from a calibration gives its uncertainty in three parts: from the inputs, from the coefficients, and the intrinsic scatter of the relation. `spec/uncertainty.md` is the full rule.

Where two papers give different forms or numbers for one quantity, both are named sets. The documentation says which paper each set follows. The library does not say which one is right.

## Units

SI everywhere: m, kg, s, rad, Pa, W/m^2, K, 1/m^3. Another unit is in the name of the argument (`ionization_energy_ev`). A flight path angle is negative below the horizon.

## Modules

| Module | Contents |
|---|---|
| `error, uncertain, settings, config` | the error type, the types of `spec/uncertainty.md`, `Settings`, `Constants` and the config text of `spec/settings.md` |
| `entry` | ballistic coefficient, the closed form for a steep ballistic entry, equilibrium glide, the planar equations of motion with an integrator, the entry corridor |
| `heating` | stagnation-point convective and radiative heating, wall temperature, heat shield estimates, shock standoff form |
| `plasma` | thermal ionization, plasma frequency, critical electron density, Debye length, attenuation of a radio wave in a plasma layer |
| `parachute` | descent rate, drag area, filling time, opening load, deployment limits, wind drift |

## Tasks (a chain, in this order)

| Task | Work |
|---|---|
| `EDL-SETTINGS-AND-CONFIG-TEXT-RS` (done) | settings, cited constants and the config text forms |
| `EDL-EXACT-NUMBERS-STAY-EXACT-RS` | exact numbers: fractions in code and config text, and the gate check |
| `EDL-ENTRY-DYNAMICS-RS` (done) | ballistic and lifting entry |
| `EDL-STAGNATION-HEATING-RS` (done) | stagnation-point heating and heat shield estimates |
| `EDL-PLASMA-AND-RADIO-BLACKOUT-RS` (done) | ionization, plasma quantities and radio blackout |
| `EDL-PARACHUTE-AND-DESCENT-RS` (done, except the opening ballistic parameter and a shipped limits record) | parachutes and wind drift |

After the chain: the batch calls, then the other languages (C, Python and R done; JavaScript next) and the user pages with worked examples.

## Batch calls and SIMD

A batch call takes one slice for each input and writes the results into a slice of the caller. Its results have the same bits as the plain function. The batch task writes these calls after the chain above. Candidates:

- velocity, deceleration and heat flux on an array of densities (a trajectory table);
- attenuation on an array of electron densities;
- descent rate on an array of densities.

A SIMD kernel (feature `simd`, off by default) is written only where a measurement shows a gain. A formula that is one or two `libm` calls for each element gives no gain; the benchmark page states the measured numbers in both cases.

## Not in this library

- Flow simulation with reacting gas, material response of a heat shield, and fabric with flow: these are programs, not functions.
- Orbits before the entry: ricemath-orbit. Collision risk: ricemath-conjunction.
- An atmosphere model: the caller gives the density, or the exponential form with a scale height.
- Any formula that could not be read with certainty in its source. The expansion note of each task names them.

## Later

- R: the `_batch` calls, `correlation=` and the struct functions (`mixture_coefficient`, `within_deployment_limits`, `wind_drift`, `landing_ellipse`) wait for C functions that the header does not have yet; the 31 scalar functions are generated (`tools/gen_r.py`).

- More planets and newer heating correlations, each as a named set.
- The coefficients of the shock standoff form for a sphere-cone, when a source that can be read has them.
- Python recipe pages beyond `python/README.md`; Python `budget=True`, Python enums and `calibrations()`, and wrappers for the struct functions (`mixture_coefficient`, `within_deployment_limits`, `wind_drift`, `landing_ellipse`, `is_blacked_out`) need C functions that the header does not have yet. Wrappers of the 31 scalar functions are generated (`tools/gen_python.py`).

Check of 2026-12-25 (owner's source rule): no function or calibration set has a paid standard as its only named source, so no item is closed by that rule. No sentence in docs/, README.md or the rustdoc says that a paper makes a work public domain.

## JavaScript package (wasm/js)

`wasm/js/` holds `@ricemath/edl`: `index.js` (hand-written runtime), `functions.js` and `functions.d.ts` (written by `tools/gen_wasm_js.py` from the C header and the Rust argument names), `index.d.ts`, `test.mjs`, `example.mjs` and the user page `README.md`. Open: batch, propagate and budget calls.
