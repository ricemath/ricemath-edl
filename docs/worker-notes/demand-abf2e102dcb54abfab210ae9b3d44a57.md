Fix the reported Fortran generator typing and container lint findings.
Preserve the existing generated interfaces and replay coverage.
Run focused generator, lint, and Fortran checks; leave the whole gate to merge tests.
Reproduced both pyright errors and FURB109; added explicit string parameter typing and tuple iteration, preserving generated output.
Pyright and refurb now pass; generator --check and language coverage pass. mw-test already supplies Cargo offline flags, so retrying without duplicate flags.
Focused tests passed via mw-test --full: binding regression and Fortran replay suite (78 scalar rows, 21 batch rows, 5 record cases, 41 settings cases, 63 invalid cases).
Final checks passed: pyright, refurb, generator --check, language checker, and diff whitespace. Whole gate intentionally left to merge tests. All requested fixes complete.
