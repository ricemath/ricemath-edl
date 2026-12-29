# Exact numbers stay exact (Rust): expansion note

## New signatures

- `pub const fn exact::fraction(num: i64, den: i64) -> Option<f64>` (`src/exact.rs`).
- `pub(crate) const fn exact::ratio(num: i64, den: i64) -> f64`: a panic in a `const` for a refused fraction.
- `pub fn Settings::set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError>`.
- Private: `parse_fraction` and `Number` (written text) in `src/config.rs`. `parse_number` reads the number text of both forms.

## Changed literals

None. Each decimal literal of `src/` is exact in binary, a power of ten, or a number of a source file; `tools/check_exact_numbers.py` finds no other. No result changes in the last bit.

## Notes

- A YAML value with a space that holds a `/` (`1 / 3`) is `BadNumber` (it was `BadSyntax` for each text with a space; other texts are unchanged).
- The two computed constants (`stefan_boltzmann_constant`, `parsec`) of `spec/constants.tsv` have the bits of the generator `tools/oracle/exact_numbers.py`.
- Tests: `tests/exact_numbers.rs`, `tests/settings_data.rs` (cases f01 to f13), the self-test of the check.
- Open: none.
