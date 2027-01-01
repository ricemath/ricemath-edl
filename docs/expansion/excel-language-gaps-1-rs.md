# Excel C-header coverage

The Office.js package adds `SETTINGS_SET_FRACTION(key, numerator, denominator)` and `SETTINGS_VALIDATE()`.
Both delegate validation to the existing core settings parser; no Rust signature or result changes.
Existing scalar worksheet functions supply range broadcasting for batch calls and optional settings for `_with` calls.
The exported Settings class supplies the existing object methods listed in the language-coverage table.

Replay tests use the generated entry, heating, parachute and plasma reference data, with relative tolerance 1e-12. The focused run passed all eight range aliases and twelve settings aliases,
along with 58 existing scalar reference rows, 48 uncertain cases and 58 propagation cases.
Fraction tests replay the existing config cases and compare against the core Settings parser, including errors and unchanged fingerprints.
The structured C calls, two-output refractive-index `_with` ABI and C setting-info catalogue remain excluded because the JavaScript bridge lacks the required marshalling;
individual reasons are in docs/language-coverage.md.
