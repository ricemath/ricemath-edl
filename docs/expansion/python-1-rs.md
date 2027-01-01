# Python record and flag calls

Added signatures: `mixture_coefficient(components) -> Measured`,
`within_deployment_limits(mach, dynamic_pressure, limits) -> LimitCheck`,
`wind_drift(layer_heights, descent_rates, wind_east, wind_north) -> WindDrift`,
`landing_ellipse(covariance, k) -> LandingEllipse`, and
`is_blacked_out(electron_density, frequency, *, settings=None) -> bool`.
The last call covers both C flag forms through the Python settings convention.

Accuracy: the replay test checks every numeric output against existing generated
`tests/data/plain_api.tsv` results to relative tolerance 1e-12, and checks flags exactly.
No Rust results, formulas, coefficients or C declarations changed.

Left out: uncertainty propagation forms for records; the C header has no such calls.

The assistant catalogue describes these five Python names. Generate its examples with
`python3 -I tools/oracle/python_assistant.py`; the inputs come from the existing plain
API oracle rows. The Rust catalogue contract checks that every plain Python function
has an entry, and the assistant check replays each example.
