# Java package com.ricemath.edl

`java/` holds the package `com.ricemath.edl`. It calls the C library (`capi/`) with the Foreign Function and
Memory API (Java 22 or later), with no dependency and no second parser: the C library reads the config text.

- `java/src/com/ricemath/edl/`: `Settings`, `Options`, `Call` (the call of a function from its table),
  `Native` (loader), `Measured`, `Uncertain`, `Warning`, `EdlException`, `Spec`, `Structured` (the five functions with arrays and records; `Edl` calls them).
- `java/generated/com/ricemath/edl/`: `Edl` and the records of two results. Written by `tools/gen_java.py`
  from `capi/include/ricemath_edl.h` with the rules of `tools/gen_python.py`; the gate runs it with `--check`.
- `java/test/`: test programs with a `main`: `ReplayTest` (`tests/data/*.tsv`), `CoverageTest` (reads the C header),
  `ErrorsTest`, `SettingsTest`, `StructuredTest` (arrays and records) (`spec/config_cases.tsv`), `ThreadsTest`, `PageExampleTest`.
- `java/README.md`: the user page; `java/examples/`: its example and output.

Library file: the system property `ricemath.edl.lib`, the variable `JRICEMATHEDL_LIB`, `java/lib/`, then
`target/release` and `target/debug`. No built library is tracked.

Open: the batch calls (`*_batch` of the C header). Python has them; this package does not.
