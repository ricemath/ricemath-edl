# C interface

**Languages:** [Rust](https://github.com/ricemath/ricemath-edl/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-edl/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-edl/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-edl/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-edl/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-edl/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-edl/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-edl/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-edl/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-edl/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-edl/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-edl/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-edl/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-edl/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-edl/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-edl/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-edl/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-edl/blob/main/vb/README.md)

The crate `ricemath-edl-capi` (folder `capi/`) gives the library to C. The header is
`capi/include/ricemath_edl.h`; it is written by `tools/gen_capi.py`. The functions
call the Rust functions, so a C call gives the same bits as the Rust call. The library allocates no memory,
keeps no state and never lets a panic cross the boundary.

The Ada library in `ada/` is written in Ada from the Rust functions and does not call this interface. Its test `coverage_tests` reads this header to list the functions that Ada has and those that are open.

## Build and link

```sh
cargo build --release -p ricemath-edl-capi          # target/release/libricemath_edl_capi.a and .so
cc -std=c99 -Icapi/include my.c target/release/libricemath_edl_capi.a -lm -ldl -lpthread -o my
```

Add `--features simd` to `cargo build -p ricemath-edl-capi` for the SIMD kernels of the batch calls. The
results have the same bits.

## Status and detail

Each function returns an `int32_t` status. `0` (`RM_EDL_OK`) is success. After an error the outputs are
unchanged (a batch call with an invalid element is the one case, see below). Each function that can fail
takes a last argument `rm_edl_detail_t *detail` (may be null): on an error it gets `kind` (the status),
`argument` and `reason` (static text, pointer and length, not NUL-terminated), and for config text the
`line`, `start` and `end`.

| Status | Name | Meaning |
| --- | --- | --- |
| 1 | `RM_EDL_NULL_POINTER` | a pointer argument is null |
| 2 | `RM_EDL_INTERNAL` | an internal error (a caught panic) |
| 3 | `RM_EDL_BAD_ARGUMENT` | text that is not UTF-8, a misaligned block |
| 4 | `RM_EDL_LENGTH_MISMATCH` | a batch call: `out_len` is not `len` |
| 10 / 11 / 12 | `RM_EDL_OUT_OF_RANGE`, `_NOT_FINITE`, `_BAD_SETTING` | the errors of the plain function |
| 20 to 22 | `RM_EDL_BAD_STD_DEV`, `_BAD_CORRELATION`, `_UNAVAILABLE` | the errors of the uncertain forms |
| 30 to 39 | `RM_EDL_CONFIG_*` | the errors of the config text |

## The settings block

The settings are an opaque block of the caller: `rm_edl_settings_size()` bytes, aligned to
`rm_edl_settings_align()`. A thread that changes a block owns it; blocks are not shared for writing.

```c
double block[64];
rm_edl_settings *s = (rm_edl_settings *)block;
rm_edl_detail_t d;
size_t applied;
rm_edl_settings_default(s, &d);
rm_edl_settings_apply_yaml(s, (const uint8_t *)yml, strlen(yml), &applied, &d);
```

Texts are a pointer and a length (UTF-8, no NUL). The `.yml` text has the section `edl:` of
`docs/pages/settings.md`, for example `"edl:\n  constants.speed_of_light: 299792458\n"`. Other functions:
`rm_edl_settings_get`, `_set`, `_set_fraction`, `_set_named`, `_apply_env_text`, `_apply_env_var`, `_yaml`
(the full text; call with a null buffer to get its size), `_fingerprint`, `_validate` and `_info`.

## Batch calls

Each export `rm_edl_<module>_<function>_batch` has this form:

```c
int32_t rm_edl_<module>_<function>_batch(
    [settings | set_key, set_key_len,]   /* as the plain function */
    const double *input_1, ..., const double *input_n,  /* len doubles each, order of the plain call */
    size_t len,
    double *out, size_t out_len,         /* out_len must be len */
    size_t *bad_index,                   /* may be null */
    rm_edl_detail_t *detail);            /* may be null */
```

- `out_len != len` gives `RM_EDL_LENGTH_MISMATCH` and `out` is unchanged.
- An element with an invalid input gets NaN in `out`; the other elements are written. The status is that of
  the plain function for the first such element (for example `RM_EDL_OUT_OF_RANGE`) and `bad_index` gets its
  index. When the status is `RM_EDL_OK`, `bad_index` is not written.
- A null pointer, or an input or output that is misaligned, gives `RM_EDL_NULL_POINTER`; `out` is unchanged.
- Each result has the bits of the plain call for that element.

| Function | Inputs (units) | Result |
| --- | --- | --- |
| `rm_edl_entry_ballistic_entry_speed_batch` | `entry_speed_m_per_s`, `entry_angle_rad`, `density_kg_per_m3`, `scale_height_m`, `ballistic_coefficient_kg_per_m2` | m/s |
| `rm_edl_heating_convective_heat_flux_batch` | `set_key`; `density_kg_per_m3`, `speed_m_per_s`, `nose_radius_m` | W/m^2 |
| `rm_edl_plasma_plasma_attenuation_db_per_m_batch` | `settings`; `electron_density_per_m3`, `frequency_hz`, `collision_frequency_hz` | dB/m |
| `rm_edl_plasma_plasma_frequency_batch` | `settings`; `electron_density_per_m3` | Hz |
| `rm_edl_parachute_descent_rate_batch` | `mass_kg`, `gravity_m_per_s2`, `density_kg_per_m3`, `drag_area_m2` | m/s |
| `rm_edl_parachute_drag_area_for_rate_batch` | `mass_kg`, `gravity_m_per_s2`, `density_kg_per_m3`, `rate_m_per_s` | m^2 |
| `rm_edl_parachute_canopy_diameter_batch` | `drag_area_m2`, `drag_coefficient` | m |
| `rm_edl_parachute_filling_time_batch` | `fill_constant`, `nominal_diameter_m`, `speed_m_per_s` | s |

The plain (single-value) calls and the calls with uncertainty (`_u`, `_propagate`) are in
`docs/pages/functions.md`.

## Threads

A call reads its inputs and writes only its own `out`. Calls on different threads are safe when each thread
has its own settings block and its own `out`; a block that is only read may be shared. The test
`capi/tests/batch.rs` runs 4 threads, each with its own block, and compares each result with the single
thread, bit for bit.

## Example

`capi/examples/batch.c` makes a settings block from a `.yml` text, runs two batch calls, shows an invalid
element and a length error. Its expected output is in `capi/examples/batch.expected`.

```sh
cc -std=c99 -Icapi/include capi/examples/batch.c target/debug/libricemath_edl_capi.a -lm -ldl -lpthread -o batch
./batch
```

## A complete program

This program asks for the plasma frequency of one electron density with the default settings.

```c
#include <stdio.h>
#include "ricemath_edl.h"

int main(void) {
  double block[64];
  rm_edl_settings *s = (rm_edl_settings *)block;
  rm_edl_detail_t d;
  const double density = 1e16;
  double hz = 0.0;
  if (rm_edl_settings_size() > sizeof block) return 1;
  if (rm_edl_settings_default(s, &d) != RM_EDL_OK) return 1;
  if (rm_edl_plasma_plasma_frequency_batch(s, &density, 1, &hz, 1, NULL, &d) != RM_EDL_OK) return 1;
  printf("plasma frequency %.3e 1/m^3 -> %.6e Hz\n", density, hz);
  return 0;
}
```

Output:

```text
plasma frequency 1.000e+16 1/m^3 -> 8.978663e+08 Hz
```

## Other languages over this interface

`python/` (ctypes), `wasm/` (WebAssembly) and `excel-xll/` (an XLL add-in for 64-bit Excel, static link; `excel-xll/build.sh`) call this header. `tools/gen_excel_xll.py` reads it to write the list of Excel functions.

## Java

The package `com.ricemath.edl` in `java/` calls this interface with the Foreign Function and Memory API
(Java 22 or later). `tools/gen_java.py` reads `capi/include/ricemath_edl.h`; see `docs/java.md`.

## Prebuilt archives

A tag `v*` builds one archive per platform (`.tar.gz`; `.zip` on Windows) with the workflow `c-release.yml`.
Each archive holds `include/ricemath_edl.h`, `lib/` (shared and static library), the licence files, and the notice.
The release also has a `SHA256SUMS.txt` file. Unpack, set the include path, and link:

```sh
tar -xzf ricemath-edl-capi-<version>-<target>.tar.gz
cc -std=c99 -I ricemath-edl-capi-<version>-<target>/include prog.c \
   -L ricemath-edl-capi-<version>-<target>/lib -lricemath_edl_capi -lm -ldl -lpthread -o prog
```

On Windows, link `ricemath_edl_capi.dll.lib` and keep the `.dll` in the folder of the program or on `PATH`.

On Linux the library is named `libricemath_edl_capi.so` and on macOS its install name is `@rpath/libricemath_edl_capi.dylib`, so a program finds it through the library path it was linked with or a standard folder (the `-Wl,-rpath` option sets the folder), not through the build folder.

## Open

`docs/pages/under-construction.md` does not exist in this repository, so no entry was added there. The
Languages line of the README names no C entry yet; the README has a short C section instead.
- Users of the C interface: `python/` (ctypes), `wasm/` (WebAssembly) and `perl/` (FFI::Platypus, `Math::RiceMath::Edl`). `tools/gen_perl.py` reads this header and writes the list of functions of the Perl package.

The Excel (Office.js) package `excel/` calls this interface through the WebAssembly build; `tools/gen_excel.py` reads this header to write its function table.

C# uses this header through `LibraryImport`: `tools/gen_csharp.py` reads it and writes `csharp/generated/`. A test reads the header and fails when a function has no C# method.

- COBOL: a GnuCOBOL program calls these functions directly with `CALL "rm_edl_..."` (`cobol/`, copybooks in `cobol/copy/`, generated by `tools/gen_cobol.py`). Give a `double` `BY VALUE` as `COMP-2`, a pointer `BY REFERENCE`, a `size_t` `BY VALUE` as `BINARY-DOUBLE UNSIGNED`.

Fortran: `fortran/src/ricemath_edl_generated.f90` binds this header with `iso_c_binding`; `tools/gen_fortran.py` writes it.

The Go library in `go/` does not call this C interface: it is a separate port with the same names and the same replay data.

## MATLAB and GNU Octave

`matlab/src/ricemath_edl_mex.c` is one MEX gateway over this interface. `tools/gen_matlab.py` reads `capi/include/ricemath_edl.h` and writes `matlab/generated/table.c` (a call table for each function with a `_u` form) and the `.m` files of `matlab/+ricemath/+edl/`. The gateway uses the plain, `_u` and `_propagate` forms and the settings calls of the library; it has no second parser. See `matlab/README.md`.

## Release notes

- 0.1.0 (not released): the first version. Plain and uncertain functions, settings calls, error codes and batch calls with arrays.

## Technical notes

The header is checked by the gate. The gate builds `capi/examples/batch.c` and compares its output with `capi/examples/batch.expected`. `tools/gen_fortran.py` writes the Fortran binding and the gate checks it.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-edl/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
