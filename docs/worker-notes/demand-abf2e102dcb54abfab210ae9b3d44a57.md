Fix the reported Fortran generator typing and container lint findings.
Preserve the existing generated interfaces and replay coverage.
Run focused generator, lint, and Fortran checks; leave the whole gate to merge tests.
Reproduced both pyright errors and FURB109; added explicit string parameter typing and tuple iteration, preserving generated output.
Pyright and refurb now pass; generator --check and language coverage pass. mw-test already supplies Cargo offline flags, so retrying without duplicate flags.
