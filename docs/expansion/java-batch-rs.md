# Java batch calls

The generated `Edl` methods call the eight existing C batch functions through Java FFM.
They use the scalar input order and SI units. Each input below is a `double[]`, and every
method returns a new `double[]`. Each also has an overload with `Options` first.

| Method | Array arguments |
| --- | --- |
| `ballisticEntrySpeedBatch` | `entrySpeed`, `entryAngle`, `density`, `scaleHeight`, `ballisticCoefficient` |
| `convectiveHeatFluxBatch` | `density`, `speed`, `noseRadius` |
| `canopyDiameterBatch` | `dragArea`, `dragCoefficient` |
| `descentRateBatch` | `mass`, `gravity`, `density`, `dragArea` |
| `dragAreaForRateBatch` | `mass`, `gravity`, `density`, `rate` |
| `fillingTimeBatch` | `fillConstant`, `nominalDiameter`, `speed` |
| `plasmaAttenuationDbPerMBatch` | `electronDensity`, `frequency`, `collisionFrequency` |
| `plasmaFrequencyBatch` | `electronDensity` |

`java/test/ReplayTest.java` replays 21 existing oracle rows from `tests/data/` across all eight
functions. The measured maximum relative error against those rows is 5.580507523077793e-16.
Every batch result also matches its scalar result bit for bit. This measures the existing fixture
cases, not the full input domain. The test covers both shipped convective fixture calibrations,
custom and process-default plasma settings, empty and singleton arrays, unequal lengths,
null inputs, invalid elements, and missing or unknown calibration keys. Inputs remain unchanged
on success and on an invalid element. The error reason includes the zero-based failing index.

`java/test/CoverageTest.java` now requires a Java method for each C batch declaration.
`tools/check_language_functions.py` removes the eight Java gaps without a naming exception
or a weaker check. No Rust result or C declaration changes.

Batch calls return plain values. Uncertain arrays, correlation propagation and single-precision
forms are outside this task. Giving a correlation matrix raises `BadCorrelation`.
The full repository gate is reserved for merge tests; the worker runs focused checks.
