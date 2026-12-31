# Assistant descriptions and search words

The catalogue covers the 32 plain public Python functions in five groups. Each entry
records input and output units, a plain summary, alternative names, an example and a
source. Batch forms appear on their base function. The Python signatures do not change.

The checker calls every example through the Python package and compares results with
relative tolerance 1e-12. All 32 stored examples pass; numerical results match exactly
in this run (maximum observed relative difference zero). All 38 plain-language questions
retrieve their intended function among the first three results. The checker self-test
rejects a missing function, an incorrect example result and an unmatched question.

The wheel test builds and installs a wheel offline, compares its catalogue bytes with
the documentation and reads the installed resource with importlib.resources.files.
Both wheel contract tests pass. The Rust metadata regression checks bibliography keys
and available forms without requiring a built C library.

Source records follow the existing function specifications. No external source was
read for this catalogue; the Billig locator remains missing. No new formulas or
calibration coefficients were introduced. JSON uses compact formatting so the two
copies fit within the task's added-line limit. The full project gate remains a merge
test and was not run in the worker.
