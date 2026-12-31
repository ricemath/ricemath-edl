# MATLAB C header coverage

The generated package adds `mixture_coefficient(keys, mass_fractions)`,
`within_deployment_limits(mach, dynamic_pressure, limits)`,
`wind_drift(heights, rates, east, north)`, `landing_ellipse(covariance, k)`,
`is_blacked_out(electron_density, frequency, ...)`,
`settings_set_fraction(s, key, numerator, denominator)`,
`settings_set_named(s, key, set_key)`, `settings_validate(s)` and
`settings_fingerprint(s)`. The README describes the returned records.

The other requested C functions use existing MATLAB scalar names or array forms;
`docs/language-coverage.md` records these names. No Rust formula or C ABI changes.
Replay checks compare numeric and record results against generated oracle data at
relative tolerance 1e-12; flags and settings fingerprints compare exactly.
The tests also cover inclusive limits, malformed records, mismatched arrays,
unknown sets, nonfinite inputs and exact fraction argument types.

No requested function is omitted. Record and blackout calls do not add uncertainty
forms that the C header does not provide.
