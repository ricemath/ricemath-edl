I will inspect the existing propagation implementation and its test coverage, then add focused overflow regressions first.
The fix should preserve the current finite calculation order and use scaled terms only after overflow.
I will check language copies if a local implementation duplicates the variance sum.
I will run focused Rust tests with the repository's offline, locked build settings; the requested full gate is unavailable in this run.
The Rust overflow regression passed and Clippy passed after extracting the standard deviation helper; I found Ada still had an unscaled duplicate and added a scaled fallback with direct regression cases. Next I will validate the Ada test build if its local toolchain is available, then inspect the final diff and report any unrun checks.
