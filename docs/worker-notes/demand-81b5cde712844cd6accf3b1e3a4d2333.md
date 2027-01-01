I inspected README.md, PLAN.md, AGENTS.md, and the three required specifications before any code change.
The shared Rust propagation routine is in src/entry.rs; codegraph also found a Go copy in go/uncertain.go.
I will add Rust and Go regressions, then preserve the existing finite summation path while handling non-finite totals safely.
The focused Rust integration and module tests passed, and the Go package test passed. mw-test rejected path selection, so I used offline locked Cargo for the named Rust test and package-local Go tests.
I added the required expansion note and changelog part; next I will check formatting and the final scoped diff, without running the blocked full gate.
Final check: Rust overflow regression, Rust plain API pins, and Go package tests pass; diff check is clean. The full gate was not run because this launcher explicitly blocks it.
