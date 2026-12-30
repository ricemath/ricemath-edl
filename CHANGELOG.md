# Changelog

## Unreleased

- Rust tests that start python3, cc, readelf, git, bash or sh print a SKIP line when the program is missing; `tools/gate.sh` sets RICEMATH_REPO_TESTS=1, so a missing program fails the gate.

- The wheels workflow publishes pyrmathedl to PyPI from a `py-v` tag (trusted publishing, one job with id-token write).
- VB.NET: example, offline gate, replay tests and user page over the C# assembly `Ricemath.Edl`.
- C# settings accept empty environment values and pass them to the C parser with a non-null pointer.

- PHP package over the C library: generated FFI calls, readonly results, errors, settings, array calls, replay tests and a user page.
- Swift 6 package for Linux over the C library: generated calls, Float overloads, uncertainty, batch calls, XCTest replay and a user page.

- Kotlin package over Java: named and default arguments, named results, uncertain calls, replay tests and a user page.

- Kotlin, PHP, Swift and Visual Basic have preparation pages, shared language links and optional package gate steps.
- The GitHub gate job (`.github/workflows/ci.yml`) has the condition `if: ${{ !github.event.repository.private }}`, so it runs only when the repository is public; `tests/ci_workflows.rs` checks that the job has this condition and no other, and that no step hides a failure.

- README.md and the crate documentation show the dependency line with `default-features = false`; verified a small path-dependent `no_std` crate with `nice -n 10 cargo build --offline --locked -j 2 --manifest-path /tmp/edl-no-std-check/Cargo.toml --target thumbv7em-none-eabihf`.

- The JavaScript example (`wasm/js/README.md`, `example.mjs`) imports `@ricemath/edl` and reads `edl.wasm` from the installed package (new export `./edl.wasm`); the gate runs the first complete block of the page from an empty folder with the packed package (`wasm/tests/readme_example.mjs`).
- The C library names itself, not the build folder: on Linux the shared library has the name `libricemath_edl_capi.so`, on macOS `@rpath/libricemath_edl_capi.dylib`, so a program linked with it starts on another machine; the release workflow checks the names and runs the library from a new folder.
- NOTICE carries the licence texts of the crates that compiled packages contain (`tools/third_party_notices.py`, checked by the gate); libm is MIT only. The wheel, the npm package and the C archive ship NOTICE with the licence files, and the wheel test checks them.
- Ada library: module `entry` (`Ricemath_Edl.Entry_Dynamics`, all functions with `_With`, `_U`, `_Propagate`), replay tests of `tests/data/entry_dynamics.tsv`, `Max_Inputs` is 6
- Ada library: module `heating` (all functions with `_With`, `_U`, `_Propagate`, the shipped heating sets by key from `tools/gen_ada.py`), AUnit replay of `tests/data/heating.tsv`.
- Go: the `U` and `Propagate` forms of the plasma and parachute functions (with the standard deviations of the settings in the variance); `openModules` of `TestCoverage` is empty, and `ElectronDensityWith` shares its core with `ElectronDensityPropagate`.
- Go: the entry module (ballistic entry, peak deceleration, equilibrium glide, entry rates, integrator and corridor) with the `U` and `Propagate` forms; `entry` leaves the list of open modules in `TestCoverage`.
- Ada library: modules `parachute` (all functions, `_U` forms) and `plasma` (all functions with `_With`, `_U`, `_Propagate`), `Ricemath_Edl.Uncertainty`, the constants as settings (`tools/gen_ada.py`), and a coverage test that fails on a missing function.

- Go: the heating module (convective, Fay and Riddell, Venus radiative, equilibrium temperature, ablation, shock standoff) with the `U` and `Propagate` forms and the coefficient sets; `TestCoverage` now fails for a missing function of a complete module.
- User pages: each page has a language line, a footer and the user-page mark; new `docs/pages/under-construction.md`; README.md has Install, Quick start, Functions and Release notes; `tools/check_pages.py` checks the pages in the gate.
- Lint standard v1: workspace lint tables, `tools/lint/` (clippy and ruff settings, `check_lints.py`, baselines), a gate step, and `expect` with a reason in place of each `allow`. No function changed.

- WebAssembly replay compares bits, not a tolerance: `wasm/tests/native_bits.rs` writes `target/wasm-native-bits.tsv` with the status and the result bits (16 hex digits, `NaN` for a NaN) of each native plain call on each row of `tests/data/`; `wasm/tests/replay.mjs` makes the same calls through the `.wasm` file and fails on any different bit or status, or on a missing row on either side. The comparison with the reference values keeps its relative tolerance of 1e-12. The check was run once with one native result changed by one bit and failed as expected. No bit difference was found, so no function in `src/` changed.
- GitHub workflow `gate` (`ci.yml`) runs on pushes to `main`, `dev-*` and `release/**` and on tags, not on each `task/...` branch push; pull requests and a per-ref concurrency group are unchanged.
- Excel (Office.js) package `excel/` (not published): custom functions `RICEMATH.EDL.*` over `wasm/js/`, `_U` and `_PROPAGATE` forms, settings functions, `tools/gen_excel.py`, replay tests and a user page; `wasm/js` gives `propagate` and the default settings.
- Excel add-in `excel-xll/` (not published): an XLL for 64-bit Excel over the C library, worksheet functions `RM_EDL_*` with `_U` forms, settings functions, a generator `tools/gen_excel_xll.py`, a host replay test and a user page.
- Java package `com.ricemath.edl` in `java/` (not published): class `Edl` with one static method for each function that has an uncertain form, `Settings`, `Options`, `EdlException`, FFM over the C library, generator `tools/gen_java.py`, replay, coverage, error, settings, thread and page tests in the gate; see `docs/java.md`.
- C# assembly `Ricemath.Edl` in `csharp/` (not published): `Edl` methods generated from the C header by `tools/gen_csharp.py`, `Settings`, `EdlException`, uncertain and array forms, a test program and a user page; the gate builds and runs it.
- COBOL package in `cobol/` (GnuCOBOL calls the C functions directly): copybooks, replay tests, settings tests, a coverage test, the generator `tools/gen_cobol.py` and the user page `cobol/README.md`.
- Go library in `go/` (module `github.com/ricemath/ricemath-edl/go`, not published): settings, config text and the modules `plasma` and `parachute`; entry, heating and the uncertain forms are open.
- MATLAB and GNU Octave package `ricemath.edl` in `matlab/` (not published): 31 functions over one MEX gateway, settings calls, uncertain results with `'StdDev'` and `'Correlation'`, written by `tools/gen_matlab.py` from the C header; Octave tests, an example and the user page `matlab/README.md` in the gate.
- Perl package `Math::RiceMath::Edl` in `perl/` (not published): 31 functions with `std_dev` and `correlation` options, class `Settings`, exception object `Math::RiceMath::Edl::Error`, `tools/gen_perl.py`, prove tests that replay the reference data, perlcritic and perltidy in the gate; see `perl/README.md`.
- Ada: Alire crate `ricemath_edl` in `ada/` (not published) with the module `parachute` (six functions and their `_Propagate` forms), settings (`standard_gravity`, `vacuum_permittivity`), AUnit tests that replay `tests/data/parachute.tsv`, a coverage test that reads the C header, `ada/gate.sh` and the user page `ada/README.md`. The modules `entry`, `heating`, `plasma` and settings from files are open.
- Fortran: package `ricemath_edl` in `fortran/` (iso_c_binding, fpm) with the functions, settings, uncertain numbers, a generator `tools/gen_fortran.py`, tests and a user page.
- R package `ricemathedl` in `r/`: 31 functions with vectors, `settings=`, `calibration=` and `std_dev=` (uncertain result), `settings()`, `settings_from_file()`, `settings_from_env()`, `set_default_settings()`, `settings_yaml()`, `describe_settings()`, errors of class `ricemath_edl_error`, registered `.Call` entry points over the C library, tests with `spec/config_cases.tsv` and the reference files, and the user page `r/README.md`. `tools/gen_r.py` writes the function list from the C header; `tools/check_r.sh` installs the package into a temporary library and runs testthat in the gate.
- WebAssembly build `wasm/` (`ricemath-edl-wasm`): the exports of the C interface, memory calls `rm_edl_wasm_alloc` and `rm_edl_wasm_free`, `wasm/build.sh`, a Node replay in the gate; see `docs/wasm.md`.
- JavaScript package `@ricemath/edl` in `wasm/js/` (not published): camelCase calls with named or plain arguments, `{value, stdDev}` for uncertain results, class `Settings`, class `EdlError`, types checked by `tsc` in strict mode, Node tests and the user page `wasm/js/README.md` in the gate. Batch, propagate and budget calls are open.
- Python: `Settings.describe()` (value, std_dev, unit, citation, origin; text or `as_dict=True`), eight `_batch` functions over lists, `array.array` and buffer objects, a wheel contract test (`python/tests/test_wheel_contract.py`), the user page `python/README.md` whose examples the gate runs (`tools/check_python_readme.py`), and the Python form in `docs/pages/settings.md`. `python/setup.py` gives the wheel a platform tag.
- Python: 31 scalar functions in `pyrmathedl` with the Rust names and argument names, `settings=`, `calibration=`, and the same name for uncertain arguments (`Uncertain` with value, std_dev, warning; `correlation=`). Written by `tools/gen_python.py` from the C header; the gate fails when the committed `functions.py` differs.
- Python package `pyrmathedl` in `python/` (ctypes over the C library, no dependency): `Settings`, `settings` read from `RICEMATH_CONFIG` and `RICEMATH_EDL_*` at import, `load_env_file`, errors that are also `ValueError`, tests with the cases of `spec/config_cases.tsv` in the gate.
- The gate builds the library for the microcontroller target `thumbv7em-none-eabihf` without the standard library, also with the feature `simd`. The build only; no test runs on such a processor.
- Module `batch`: eight batch calls (slices in, slice out, typed length errors) with the scalar kernel, bit for bit equal to the plain functions; choice and SIMD candidates in `docs/benchmarks.md`.

- Source rule of the owner (2026-12-25) in AGENTS.md: public papers, government publications and open works only; no paid standard.
- The rules of the library: settings with cited constants (`spec/settings.md`), uncertainty and exact numbers (`spec/uncertainty.md`), the first set of constants and the planner records of the calibrations.
- Settings and cited constants, the uncertainty types, and the config text forms (`.yml` and `.env`) with an example.
- Exact numbers stay exact: the module `exact` (`fraction`), fractions `p/q` in config text, `Settings::set_fraction`, fractions in the written text of `yaml()`, and the gate check `tools/check_exact_numbers.py` (`spec/exact.md`).
- Module `entry`: ballistic coefficient, ballistic entry speed, peak deceleration (m/s^2 and g), equilibrium glide speed and range, the planar equations of motion, a fixed-step Runge-Kutta integrator and the entry corridor; the setting `standard_gravity`.
- Module `heating`: convective heat flux (Sutton-Graves sets, NASA TR R-376 gases and mixtures), Fay and Riddell, Newtonian velocity gradient, radiative heat flux for Venus, radiative equilibrium temperature, ablated mass, recession depth and the shock standoff form; the calibration sets are listed in `docs/pages/calibrations.md`.
- Module `plasma`: Saha ionization fraction and electron density, plasma frequency, critical electron density, Debye length, cold plasma refractive index, attenuation in dB/m and for a layer, and the blackout flag; new setting `vacuum_permittivity`.
- Module `parachute`: descent rate, drag area, canopy diameter, filling time, opening load (N and g), deployment limit check, wind drift with covariance and landing ellipse.

## Unreleased

- Ada library: modules `parachute` (all functions, `_U` forms) and `plasma` (all functions with `_With`, `_U`, `_Propagate`), `Ricemath_Edl.Uncertainty`, the constants as settings (`tools/gen_ada.py`), and a coverage test that fails on a missing function.

- C interface: the `_batch` exports of the 8 batch functions (status `RM_EDL_LENGTH_MISMATCH`), feature `simd` of `capi/`, the example `capi/examples/batch.c` checked by the gate, and `docs/c-api.md`.
- Added the workspace member `capi/` (`ricemath-edl-capi`): C interface with error codes and the settings record with the config text, header `capi/include/ricemath_edl.h` written by `tools/gen_capi.py`, and a C99 smoke test in the gate.
- C interface: the `_u` and `_propagate` exports of 31 functions of the modules `entry`, `heating`, `parachute` and `plasma`, generated by `tools/gen_capi.py` from one table into `capi/src/forms.rs`. A warning is a field of the result; an output that is not available gives `RM_EDL_UNAVAILABLE` and the reason in the detail. The crate has no `_budget` function yet, so none is exported (the struct `RmEdlBudget` is ready). `parachute::wind_drift_u` is not exported (open).
- The GitHub check runs in the shared tool image; its setup fetches every tracked Cargo lockfile before the offline gate.
