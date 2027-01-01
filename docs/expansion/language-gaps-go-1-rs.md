# Go batch coverage

The Go package adds these calls, each returning `error` and writing to the caller's
`out []float64`. Every numeric input below is a `[]float64`; `set` is a
`ConvectiveSet`, and `settings` is a `*Settings` (nil selects defaults).

- `BallisticEntrySpeedBatch(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient, out)`
- `ConvectiveHeatFluxBatch(density, speed, noseRadius, set, out)`
- `CanopyDiameterBatch(dragArea, dragCoefficient, out)`
- `DescentRateBatch(mass, gravity, density, dragArea, out)`
- `DragAreaForRateBatch(mass, gravity, density, rate, out)`
- `FillingTimeBatch(fillConstant, nominalDiameter, speed, out)`
- `PlasmaAttenuationDbPerMBatch(settings, electronDensity, frequency, collisionFrequency, out)`
- `PlasmaFrequencyBatch(settings, electronDensity, out)`

The implementation calls the existing Go scalar functions. A length mismatch returns
`*BatchLengthError` before writing output. Invalid elements become NaN, all other
elements are evaluated, and `*BatchElementError` wraps the first scalar error and
its index. Shifted overlaps between input and output slices are unsupported.

`TestBatchReplay` replays 21 rows from the existing oracle files in `tests/data/`,
including both Mars and air convective sets. All results have the same bits as the
corresponding Go scalar calls. Maximum observed relative error against the oracle
is 5.58e-16 (plasma attenuation), below the existing replay tolerance of 1e-12.
`TestBatchEdges` covers empty slices, mismatches in every input, identical input and
output slices, nonfinite elements and continued evaluation after errors.
`TestBatchSettings` covers custom and invalid settings for both plasma batches.
All three tests finish below one second each, including the race-enabled run.
The header coverage test now requires batch forms as well as the existing forms.

The settings operations already exist as `Settings.ApplyYAML`, `Settings.YAML`,
`Settings.Fingerprint` and `len(SettingsInfo())`. Their equivalents are recorded
in `docs/language-coverage.md`; existing configuration and settings tests exercise
them. No duplicate settings API, new calibration data, Rust formula change or C
header change is included. The other 27 Go register entries remain unchanged.

Validation: the Go race suite passes; `mw-test --full tests/language_parity.rs`
passes nine tests; the language checker and its self-test pass for 122 functions
and 13 languages; `tools/gen_go.py --check` and whitespace checks pass. The full
project gate is reserved for merge tests by the execution instructions.
