Plan: make python3-dependent Rust tests SKIP unless RICEMATH_REPO_TESTS=1; accept / and \ in path check; gate sets the var; changelog line.
- Read the four test files that start programs (exact_numbers, user_pages, ci_workflows, soname). Adding one available() helper per file: SKIP line when the program cannot start, panic when RICEMATH_REPO_TESTS=1.
- Next: edit the four files, accept both separators in the exact_numbers path check, set RICEMATH_REPO_TESTS=1 on the gate cargo test line, add CHANGELOG line, run the focused tests.
- Edits applied to 4 test files, gate line and CHANGELOG. Next: run cargo test focused, clippy.
- clippy + tests run
