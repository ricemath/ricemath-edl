# Random C input check

No Rust API signature changes. `tools/random_check.py` adds `--count`, `--table`,
`--library`, `--self-test` and `--list-not-drawn` tool options. The gate part runs
the checker after the C library build and rejects missing prerequisites or cases.

A seeded run with seed 17 checked 6600 cases over 33 C functions: zero mismatches
under the bitwise uncertainty-value check and finite/nonnegative uncertainty check.
This is a consistency check, not an independent measurement of mathematical accuracy.
The existing header has no binary32, ratio or integer number-form exports; stand-ins
exercise those comparison paths. Settings records, text keys, general arrays and
multiple outputs remain explicitly outside the draw set.
