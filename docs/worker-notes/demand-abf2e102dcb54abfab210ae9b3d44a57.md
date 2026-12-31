Implement the thirteen named Fortran gaps through the existing generator.
Keep Rust results and the C header unchanged; reuse generated replay fixtures.
Read repository and Fortran rules, then add focused failing tests before wrappers.
Run focused checks only; the merge runner owns the full project gate.
Confirmed thirteen missing bindings; added a Rust regression and removed their coverage exemptions before implementation.
- 2026-12-31T22:47:07Z launcher: no commit for 60 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-abf2e102dcb54abfab210ae9b3d44a57.md, fortran/test/test_coverage.f90, tests/fortran_gaps.rs.
The initial Rust and Fortran coverage regressions failed on the expected missing bindings. Added generated batch and record wrappers plus settings validation; checking compiler diagnostics next.
Language checker now reports zero Fortran gaps, with no exceptions. Added record oracle replays and invalid-input tests; batch replay count includes four heating rows, so the expected total is eighteen.
Record replay tests pass. Added all-batch checks for strided inputs and outputs, empty arrays, each length mismatch, and partial failure indices; resolving strict Fortran warning checks.
Documented all new signatures, result records and batch error semantics. Oracle record inputs now come directly from generated plain_api.tsv; checking focused tests, generator consistency and lint differences.
Fortran suite passes: 125 C functions bound, 78 scalar and 21 batch oracle rows, 5 record cases, 41 settings cases and 63 existing invalid-input cases. Added an explicitly invoked Rust harness so mw-test can run the Fortran suite.
Finished: mw-test passed both Rust tests including the Fortran replay harness; generator check, language checker, Ruff and diff checks passed. Fortran gaps decreased from thirteen to zero with no new line. Full gate remains reserved for merge tests.
