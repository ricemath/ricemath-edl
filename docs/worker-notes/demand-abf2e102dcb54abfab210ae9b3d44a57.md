Implement the thirteen named Fortran gaps through the existing generator.
Keep Rust results and the C header unchanged; reuse generated replay fixtures.
Read repository and Fortran rules, then add focused failing tests before wrappers.
Run focused checks only; the merge runner owns the full project gate.
Confirmed thirteen missing bindings; added a Rust regression and removed their coverage exemptions before implementation.
