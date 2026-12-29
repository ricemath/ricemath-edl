# Expansion note: parachute and descent

## New signatures (module `parachute`)

- `descent_rate(mass, gravity, density, drag_area)`, `drag_area_for_rate(mass, gravity, density, rate)`, `canopy_diameter(drag_area, drag_coefficient)`, `filling_time(fill_constant, nominal_diameter, speed)`, `opening_load(dynamic_pressure, drag_area, opening_load_factor, load_reduction_factor)`: each with `_u` and `_propagate`.
- `opening_load_g`, `opening_load_g_with`, `opening_load_g_u`, `opening_load_g_propagate` (setting `standard_gravity`).
- `within_deployment_limits(mach, dynamic_pressure, &DeploymentLimits) -> LimitCheck`.
- `wind_drift(...) -> WindDrift`, `wind_drift_u(...) -> WindDriftU` (2 by 2 covariance, time standard deviation).
- `landing_ellipse(&covariance, k) -> LandingEllipse`.

No new setting and no new calibration set. The three reports of step 2 are not in `docs/sources/` (the run was offline), so PROVENANCE.md has no new row and nothing was read from them.

## Accuracy

Values and gradients equal `tools/oracle/parachute.py` (mpmath, 50 digits) to a relative 1e-12 (values) and 1e-9 (gradients). The drift covariance equals the generator to 1e-12. A Monte Carlo check with a fixed seed (5 layers, 20000 draws) agrees with `wind_drift_u` within 3 % in the standard deviation of each drift. The task numbers hold: 6.3267007877 m/s, 40 m^2, shares 0.3934693403 and 0.9888910035.

## Left out, with the reason

- `opening_ballistic_parameter`: no document that was read prints a definition. Open.
- A shipped record of tested deployment limits for a disk-gap-band canopy: the three reports were not read. Open.
- `wind_drift_propagate` and forms of `landing_ellipse`: the inputs are slices and a matrix, and the library has no allocation; `wind_drift_u` gives the covariance. `within_deployment_limits` returns flags and has the plain form only.
- Batch functions: left to the batch tasks.
