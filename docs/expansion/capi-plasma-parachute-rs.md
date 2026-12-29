# C library: modules plasma and parachute

Status: complete for the plain and `_with` forms of all public functions of both modules.
The `_u` and `_propagate` forms and `wind_drift_u` are not in the C library yet (open).

## New signatures

All return an `int32_t` status; outputs stay unchanged after an error. Names are
`rm_edl_<module>_<function>` and `..._with` (settings block first).

- plasma: `ionization_fraction`, `electron_density`, `plasma_frequency`, `critical_electron_density`,
  `debye_length`, `plasma_attenuation_db_per_m`, `layer_attenuation_db`, `plasma_refractive_index`
  (two outputs: real and imaginary part), `is_blacked_out` (`int32_t` flag). Each has a `_with` form.
- parachute: `descent_rate`, `drag_area_for_rate`, `canopy_diameter`, `filling_time`, `opening_load`,
  `opening_load_g` and `opening_load_g_with`, `within_deployment_limits` (struct `rm_edl_deployment_limits_t`
  in, `rm_edl_limit_check_t` out), `wind_drift` (four arrays and one count), `landing_ellipse`
  (covariance as 4 doubles, row by row).

Neither module has a calibration set, so no function takes a set key.

## Accuracy

The exports call the Rust functions. capi/tests/plasma_parachute.rs compares the results with the Rust
calls bit for bit on every row of tests/data/plasma.tsv and tests/data/parachute.tsv.

## Left out

`_u`, `_propagate`, `wind_drift_u`.
