# Python package pyrmathedl

The Ada library in `ada/` has the same function names for the module `parachute` (see `ada/README.md`).

`python/` holds the package `pyrmathedl`. It calls the C library (`capi/`) with `ctypes`; it has no
dependency and no YAML parser. Python opens files and reads the environment; the C library parses the text.

- `Settings()`: the defaults. `Settings.from_file("ricemath.yml")`, `Settings.from_env()`,
  `load_env_file(".env")` (a new `Settings`; `os.environ` does not change), `yaml()`, `fingerprint()`, `copy()`.
- A key is an attribute: `s.vacuum_permittivity`, `s.constants_speed_of_light` (a `.` of a key is `_`).
  A read gives a `Measured` (a float with `std_dev`). Set with a float, `(value, sd)`, or a `Fraction` (it
  stays exact); a set field takes its key text: `s.constants = "codata2022_iau2015"`.
- `pyrmathedl.settings`: the object of the package. At import it reads the file of `RICEMATH_CONFIG`, then the
  variables `RICEMATH_EDL_*` (`.` of a key is `__`). It never searches a folder.
  Order: defaults, file, environment, values that the program sets, the argument `settings=` of one call.
- Errors: `ConfigError` and `SettingError` (both `EdlError`, a `ValueError`) with `kind`, `line`, `key`, `reason`.
  A wrong file at import gives the file name and the line.
- Functions with `settings=`: `radiative_equilibrium_temperature`, `plasma_frequency`.

Open: wrappers for the other public functions of `docs/pages/functions.md`.

Library file: the loader looks in `python/pyrmathedl/_lib/`, then `target/release` and `target/debug`, and
in the file that `PYRMATHEDL_LIB` names. No built library is tracked.

Tests: `python3 -I python/tests/test_settings.py` (run by `tools/gate.sh`).

The Excel (Office.js) package `excel/` has the same settings calls: `SETTINGS_FROM_YAML`, `SETTINGS_FROM_ENV`, `SETTINGS_SET`, `SETTINGS_DEFAULTS`, `SETTINGS_YAML` and `SETTINGS_DESCRIBE`.
The same library is also in other languages with the same function names, settings and errors: JavaScript (`wasm/js/`) and Excel (`excel-xll/`, worksheet names `RM_EDL_<MODULE>_<NAME>`).

The Java package `com.ricemath.edl` in `java/` has the same functions, settings and errors; see `docs/java.md`.

The C# assembly `Ricemath.Edl` (`csharp/`) has the same functions, settings and errors; see `csharp/README.md`.

The same C library serves COBOL: see `cobol/README.md` (a COBOL program calls the `rm_edl_*` functions with `CALL`).

Go: the same calls are in `go/` (package `edl`); see `go/README.md`.
The MATLAB and GNU Octave package `matlab/` has the same function names, settings and error kinds; see `matlab/README.md`.
The Perl package `Math::RiceMath::Edl` in `perl/` has the same function names, settings and errors; see `perl/README.md`.
The Fortran package in `fortran/` has the same function names, settings and errors (see `fortran/README.md`).
