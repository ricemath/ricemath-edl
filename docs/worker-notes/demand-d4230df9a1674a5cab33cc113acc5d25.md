I will inspect the Kotlin package against the fixed work packet and repository rules.
I will keep changes in Kotlin and its generator, with the requested changelog correction if needed.
I will run the named Kotlin, page and lint checks and record concrete results.
The base has only the Kotlin generator and gate scaffold; wrappers, tests and the finished page are absent. I will add tests first, then generate forwarding adapters and verify them.
The initial Kotlin gate fails because the exclusion table is absent. Added TestMain.kt covering live-header coverage (including an injected missing symbol), Java-data replay, errors and page extraction; completed the page and generated adapters. The first build is running.
The first build compiled Java and Kotlin successfully, then exposed a coverage-test gap for the Java Settings alias. Added an explicit alias check and fixed the generator's remaining ruff line-length issue; rerunning focused checks next.
Generator ruff, page checks and lint-standard checks pass. A repository integration test still requires Kotlin to remain in preparation; I am running that focused Rust test to establish whether it blocks the required green gate.
Rust user_pages confirms the conflict: preparation_pages_name_the_available_interface fails because it requires the Kotlin preparation marker. Its other six tests pass. The task's edit-only list does not include this Rust test; I will finish the authorized Kotlin work and request the narrowly scoped test update.
Kotlin coverage accounts for every current C function and replay passes 72 Java-data rows. Page checking caught inherited Object methods in the reflection list; restricted it to declared wrapper methods. Added prerequisite contract tests and correlation/result conversion checks.
