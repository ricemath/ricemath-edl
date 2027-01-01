I inspected README.md, PLAN.md, AGENTS.md, and the three required specifications before any code change.
The shared Rust propagation routine is in src/entry.rs; codegraph also found a Go copy in go/uncertain.go.
I will add Rust and Go regressions, then preserve the existing finite summation path while handling non-finite totals safely.
