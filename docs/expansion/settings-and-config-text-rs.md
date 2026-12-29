# Settings, constants and config text (Rust)

## Public signatures

- `error`: `enum Error { OutOfRange { argument }, NotFinite { argument }, BadSetting { setting } }` (non_exhaustive, `Display`, `std::error::Error` with feature `std`).
- `uncertain`: `Measured<T>` (`Measured<f64>::new(f64, f64) -> Result<Self, UncertainError>`, `const exact(f64)`, `value()`, `std_dev()`), `WarningKind`, `Warning`, `Uncertain<T>`, `Unavailable`, `Field<T>`, `UncertainError`, `Propagated<T, N>`, `Budget<T>`, `linear_from_log10(Measured<f64>) -> (f64, f64, f64)`, `log10_from_linear(Measured<f64>) -> Result<Measured<f64>, Error>`. Crate-private: `quadrature`, `linear_scatter`, `Budget::from_parts`.
- `settings`: `Constants` (17 `Measured<f64>` fields, `key`, `citation`, `CODATA2022_IAU2015`, `KEYS`, `by_key`, `solar_mass`), `Settings { constants }`, `Settings::DEFAULT`, `SettingInfo`, `Settings::{info, get, set, set_named, validate}`, `named_set_value`.
- `config`: `Settings::{apply_yaml, apply_env_text, apply_env_var, from_yaml, yaml, fingerprint}`, `ConfigError { kind, line, start, end }`, `ConfigErrorKind`.

A later task adds a setting with one entry of `settings::TABLE`, one line of `spec/settings.tsv` and the field.

## Accuracy

No formula yet. Each value is compared bit for bit with its line of `spec/constants.tsv` (`tests/settings_data.rs`); 28 config cases of `spec/config_cases.tsv` pass.

## Left out and open

- Item 5 (sources): done. The five documents are in `docs/sources/` with sha256 and terms in PROVENANCE.md. Each of the 17 constants was read again in its document (CODATA Tables XXXII and XXXIII; IAU B3 Table 1 and Section 5; IAU B2 Eq. 1; Endnote 4 of arXiv:1510.07674; the time units of arXiv:1409.7583) and the citation says `read: direct`. Difference of reading: none for the printed digits. For the Stefan-Boltzmann constant and the parsec the documents print a truncated number ("5.670 374 419 . . . e-8", "3.085 677 581 491 . . . e16"); the file value is the full computed number, which agrees with the printed digits.
- The test "a changed setting changes a function that uses it" needs a function; it comes with the first function task.
- A `Constants` value with a user key that is not a named set is written without a `set:` line; its text gives back the named base set with the same numbers, not an equal key.
