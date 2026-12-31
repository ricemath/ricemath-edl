# Lint exception cleanup, part 3

The baseline falls from 60 exceptions to 49. No public signatures or numerical formulas change.
The existing C batch tests compare each output bit with the scalar Rust call and check errors,
unchanged outputs and concurrent settings. The WebAssembly host tests check allocation and
configuration, and the native fixture replay writes the same status and result bits as before.
There is no approximation change and therefore no new measured numerical accuracy.

The unused private uncertainty helpers had no callers; removing them clears their dead-code
exceptions without changing any exported function. The heating example reports errors through
Result. The exact fraction unit test compares integer representations of the result bits.
The native fixture reader reports malformed numbers and wrong arity through Result.

The WebAssembly settings test retains the cast-alignment exception because the allocator
returns a byte pointer: the test checks the allocator alignment against the Settings alignment
before casting it. Every unsafe call now has its own block and safety explanation in the changed
C batch and WebAssembly host tests. The heating example still prints its calculated results.

The C batch module also drops a redundant exception inherited from its parent module.

Other baseline entries remain outside this cleanup. Their file names and counts are the joined
output of `python3 -I tools/parts.py --show tools/lint/baseline.txt`. The full project gate is
reserved for merge testing by the session instructions.
