# Lint exception repair

The retained review failure came from counting the joined lint baseline and its
source parts together. The checker now uses the same keyed join as tools/parts.py,
so writer replacements and deletions apply once. It works in a fresh checkout
without generated files and ignores stale generated baseline text.

No public signatures or numeric operations changed in this repair. The inherited
implementation reduced the baseline from 84 to 61 exceptions; comparison against
the assigned base found no increased file count. The lint checker verifies that
remaining Rust exceptions have reasons.

The Rust regression tests a removed exception, an absent or stale generated file,
a replacement count, a mismatched count, and a missing reason. It first failed
with the reported baseline mismatch and now passes in less than one second.

Validation passed: 54 selected root tests, 12 C-interface tests, one WebAssembly
native bit-comparison test, workspace clippy for all targets, cargo fmt, ruff for
the changed checker, and check_lints.py. The fixture suites include bit comparisons
against the existing generated reference data. No new numerical accuracy claim
is made. Whole-gate validation remains with the merge tests by run instruction.

The packaged-test review was reproduced with the assigned-base manifest: the
standalone `tests/lint_baseline.rs` target failed because its tools were absent.
Its regression implementation now lives in `tools/lint/baseline_tests.rs`, loaded
by `tests/exact_numbers.rs`, which the base manifest already excludes from the
package. There is no manifest change and no skip of the regression in the
repository. Baseline reductions are in `tools/lint/baseline.d/lint-exceptions.txt`;
the shared baseline frame is unchanged from the assigned base. The rebuilt archive
excludes the regression and its repository-only host target; all 41 selected
entry, heating, parachute and plasma tests passed from the unpacked crate.

Files with remaining exceptions for the continuation:

- `capi/src/batch.rs`
- `capi/src/forms.rs`
- `capi/src/lib.rs`
- `capi/tests/batch.rs`
- `capi/tests/config_cases.rs`
- `capi/tests/heating.rs`
- `capi/tests/plasma_parachute.rs`
- `capi/tests/uncertain.rs`
- `examples/heating.rs`
- `examples/read_config.rs`
- `src/batch/kernel.rs`
- `src/config.rs`
- `src/entry.rs`
- `src/exact.rs`
- `src/heating.rs`
- `src/parachute.rs`
- `src/plasma.rs`
- `src/settings.rs`
- `src/uncertain.rs`
- `tests/heating.rs`
- `wasm/src/lib.rs`
- `wasm/tests/blocks.rs`
- `wasm/tests/native_bits.rs`
