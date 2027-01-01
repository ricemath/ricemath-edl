I will check the current uncertainty propagation code and task-listed tests.
I will preserve finite-result operation ordering and ensure overflow cannot become zero.
I will format the touched Rust files and run focused tests, since whole-gate execution is prohibited here.
Rust formatting was applied; the first cargo invocation used an unsupported `-j` position.
The Rust overflow unit test and all Go tests pass with the corrected command.
Next I am reviewing the base diff and formatting check, then I will close with the evidence available without running the prohibited whole gate.
The crate-wide Rust test run completed successfully: 102 passed, 0 failed, 1 ignored; Go tests and rustfmt check pass.
The whole gate was not run because this task explicitly prohibits it; final evidence records the focused test and formatter results.
