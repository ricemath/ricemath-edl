I will inspect the retained Fortran implementation and its packaged-crate test failure.
I will keep the change scoped to the task and preserve the existing API and generated bindings.
I will run focused tests and generator checks; the whole gate belongs to merge tests.
The binding test already skips absent Fortran sources; the ignored replay test still attempts fpm in the unpacked crate. I am reproducing that path before adding its guard.
Reproduced the ignored replay test failure with an empty package root and added its missing-directory guard. mw-test incorrectly passes pytest collection flags to Cargo here; direct focused Rust validation is needed as a fallback.
Language coverage and user pages pass. Generator checks are running; focused Cargo tests also exercise the existing Fortran oracle replays. The packaged-context harness is being rerun with no external executables on PATH.
Both Rust tests pass in the checkout and in a package-like root with no executables on PATH. Fortran passed 125 bindings, 63 invalid cases, 5 record replays, 78 scalar rows, 21 batch rows, and 41 settings cases. All 13 main-gate generator checks and lint checks passed; checking nested language generators next.
Finished: optional replay now skips the unpacked crate safely. Checkout and package-context Rust tests pass, as do Fortran replays, all 17 gate-referenced generator checks, pages, coverage, formatting, parts, and lint. The whole gate was not run, as instructed; merge tests must verify GATE GREEN.
