# Fortran C interface parity

The Fortran package now binds all thirteen functions of this task. Eight batch
subroutines use scalar names with `_batch`, caller-owned output arrays and a
one-based optional `bad_index`. The record functions are `mixture_coefficient`,
`within_deployment_limits`, `wind_drift` and `landing_ellipse`; validation is
`settings_t%validate`. Full signatures are in `fortran/README.md`.

Replay tests compare batch values against the shared entry, heating, parachute
and plasma oracle rows with relative tolerance 1e-12. Record tests replay the
mixture value, wind drift and ellipse shares from `tests/data/`. Exact geometric
and deployment-boundary checks supplement those rows. This binding adds no
numerical formulas and changes no Rust result or C declaration. Focused checks
passed for 21 batch oracle rows, 78 existing scalar rows, 5 record cases,
41 settings cases and 63 existing invalid-input cases. New batch edge checks
cover every input length, output length, empty calls, strided arrays, and the
first failed element. Plasma batches also match scalar calls with changed settings.

The task leaves uncertainty and covariance propagation for these record calls
outside its scope. It adds no coverage exception.
