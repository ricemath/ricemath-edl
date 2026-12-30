# Changelog

## Not released

<!-- parts -->

## 0.1.0

First release.

- The root `Cargo.toml` keeps `publish = false` on the development branch; only the release copy on `main` removes it.
- Rust tests that start python3, cc, readelf, git, bash or sh print a SKIP line when the program is missing; `tools/gate.sh` sets RICEMATH_REPO_TESTS=1, so a missing program fails the gate.
- A review that sets SKYBUILD_REVIEW_BASE runs only the gate steps of the languages that changed (`tools/gate_scope.py`); the merge gate runs every step.
- The wheels workflow publishes pyrmathedl to PyPI from a `py-v` tag (trusted publishing, one job with id-token write).
- VB.NET: example, offline gate, replay tests and user page over the C# assembly `Ricemath.Edl`.
- C# settings accept empty environment values and pass them to the C parser with a non-null pointer.

- docs/number-forms-reasons.tsv lists, for 11 functions, the existing `_u` form or the reason that none fits; tests/uncertain_rest.rs checks the list.
- Rust crate `ricemath-edl` (`no_std`, one dependency): functions for entry, heating, plasma (radio blackout) and parachute descent, each with a plain form and an uncertain form.
- Module `entry`: ballistic coefficient, entry speed, peak deceleration, equilibrium glide, planar equations of motion, a Runge-Kutta integrator and the entry corridor.
- Module `heating`: convective heat flux (Sutton-Graves sets, NASA TR R-376 gases and mixtures), Fay and Riddell, Newtonian velocity gradient, radiative heat flux for Venus, radiative equilibrium temperature, ablated mass, recession depth and shock standoff.
- Module `plasma`: Saha ionization, electron density, plasma frequency, critical density, Debye length, refractive index, attenuation and the blackout flag.
- Module `parachute`: descent rate, drag area, canopy diameter, filling time, opening load, deployment limits, wind drift and landing ellipse.
- Settings with a citation for each constant, config text in `.yml` and `.env` forms, and exact fractions (`p/q`).
- Batch calls, with an opt-in `simd` feature that gives the same bits as the scalar calls.
- C interface (`ricemath-edl-capi`) with error codes, a header, uncertain, propagate and batch exports.
- Packages over the C library or the crate: Python (`pyrmathedl`), WebAssembly and JavaScript, Go, R, Perl, Java, Kotlin, C#, VB.NET, PHP, Swift, Ada, Fortran, COBOL, MATLAB, Excel (custom functions) and an Excel XLL add-in.
- The wheels workflow publishes `pyrmathedl` to PyPI from a `py-v` tag.
