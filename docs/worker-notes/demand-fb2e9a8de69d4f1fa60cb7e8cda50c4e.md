Plan: make python3-dependent Rust tests SKIP unless RICEMATH_REPO_TESTS=1; accept / and \ in path check; gate sets the var; changelog line.
- Read the four test files that start programs (exact_numbers, user_pages, ci_workflows, soname). Adding one available() helper per file: SKIP line when the program cannot start, panic when RICEMATH_REPO_TESTS=1.
- Next: edit the four files, accept both separators in the exact_numbers path check, set RICEMATH_REPO_TESTS=1 on the gate cargo test line, add CHANGELOG line, run the focused tests.
- Edits applied to 4 test files, gate line and CHANGELOG. Next: run cargo test focused, clippy.
- clippy + tests run
- 2026-12-30T04:15:08Z launcher: no commit for 60 s; 283 s elapsed. Files changed so far: CHANGELOG.md, capi/tests/soname.rs, docs/worker-notes/demand-fb2e9a8de69d4f1fa60cb7e8cda50c4e.md, tests/ci_workflows.rs, tests/exact_numbers.rs, tests/user_pages.rs, tools/gate.sh.
- 2026-12-30T04:16:10Z launcher: no commit for 60 s; 345 s elapsed. Files changed so far: CHANGELOG.md, capi/tests/soname.rs, docs/worker-notes/demand-fb2e9a8de69d4f1fa60cb7e8cda50c4e.md, tests/ci_workflows.rs, tests/exact_numbers.rs, tests/user_pages.rs, tools/gate.sh.
- 2026-12-30T04:17:17Z launcher: no commit for 60 s; 412 s elapsed. Files changed so far: CHANGELOG.md, capi/tests/soname.rs, docs/worker-notes/demand-fb2e9a8de69d4f1fa60cb7e8cda50c4e.md, tests/ci_workflows.rs, tests/exact_numbers.rs, tests/user_pages.rs, tools/gate.sh.
- 2026-12-30T04:18:19Z launcher: no commit for 61 s; 473 s elapsed. Files changed so far: CHANGELOG.md, capi/tests/soname.rs, docs/worker-notes/demand-fb2e9a8de69d4f1fa60cb7e8cda50c4e.md, tests/ci_workflows.rs, tests/exact_numbers.rs, tests/user_pages.rs, tools/gate.sh.
