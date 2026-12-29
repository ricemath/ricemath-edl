# R package ricemathedl

Folder `r/`. The package calls the C library (`capi/`) through registered `.Call` entry points; the
library is linked as a static file (`EDL_CAPI_INCLUDE`, `EDL_CAPI_LIB` name the header folder and the file).

## Signatures

- 31 functions with the Rust names and argument names, for example
  `debye_length(temperature, electron_density, std_dev = NULL, settings = NULL)`. Arguments are numeric
  vectors; length 1 is repeated, other lengths must be equal, length 0 gives length 0.
- `calibration =` for the functions with a calibration set. `settings =` for the functions that read settings.
- `std_dev =` (a named list, a named numeric vector or one number for each argument) gives a list of class
  `ricemath_uncertain` with `value`, `std_dev` and `warning` (empty text for none). `plasma_refractive_index`
  gives a complex vector, or `list(re, im)` of uncertain numbers.
- `settings()`, `settings_from_file()`, `settings_from_env()`, `settings_from_env_text()`,
  `set_default_settings()`, `settings_yaml()`, `describe_settings()`, `settings_get()`, `settings_set()`,
  `settings_fingerprint()`. A settings object is never changed in place; `describe_settings()` gives a data
  frame with the origin of each key (`default`, `file <path>`, `environment variable <name>`, `program`).
- Errors are conditions of class `ricemath_edl_error` with `kind`, `argument`, `reason`, `line` and `index`
  (the row of a vector call).

## Reading of the settings

When the package is loaded: defaults, then the file that `RICEMATH_CONFIG` names, then the variables
`RICEMATH_EDL_*`. No other file is read. The parser is the one of the C library.

## Left out

- `_batch` calls (a vector call loops in C and gives the same bits as the plain call), `correlation=`,
  and the struct functions (`mixture_coefficient`, `within_deployment_limits`, `wind_drift`,
  `landing_ellipse`): the C header has no plain form for them.
- The `origin` of a key of a file is the file, not the line.
- No `R CMD check` run: the gate installs the package and runs the testthat tests.
