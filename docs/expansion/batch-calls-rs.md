# Expansion note: batch calls (part 1, scalar kernels)

## New signatures (module `batch`)

Each call returns `Result<Option<ElementError>, BatchError>`. `BatchError::LengthMismatch { argument, expected, found }` is the
only length error; the result slice `out` gives the length and nothing is written when a slice differs. An element with an invalid
input gets NaN in `out`; the call returns `Ok(Some(ElementError { index, error }))` for the first such element.

- `ballistic_entry_speed_batch(entry_speed: &[f64], entry_angle: &[f64], density: &[f64], scale_height: &[f64], ballistic_coefficient: &[f64], out: &mut [f64])`
- `convective_heat_flux_batch(set: &ConvectiveSet, density: &[f64], speed: &[f64], nose_radius: &[f64], out: &mut [f64])`
- `plasma_attenuation_db_per_m_batch(settings: &Settings, electron_density: &[f64], frequency: &[f64], collision_frequency: &[f64], out: &mut [f64])`
- `plasma_frequency_batch(settings: &Settings, electron_density: &[f64], out: &mut [f64])`
- `descent_rate_batch(mass: &[f64], gravity: &[f64], density: &[f64], drag_area: &[f64], out: &mut [f64])`
- `drag_area_for_rate_batch(mass: &[f64], gravity: &[f64], density: &[f64], rate: &[f64], out: &mut [f64])`
- `canopy_diameter_batch(drag_area: &[f64], drag_coefficient: &[f64], out: &mut [f64])`
- `filling_time_batch(fill_constant: &[f64], nominal_diameter: &[f64], speed: &[f64], out: &mut [f64])`

Also: `batch_kernel() -> &'static str` (`"scalar"`), `BatchError`, `ElementError`, `BatchResult`.

## Accuracy

Each element has the same bits as the plain function (tests/batch.rs compares `to_bits` on the fixture rows, lengths 0, 1, 63, 64, 65 and 200,
and NaN, infinity and invalid values in one element). The kernel calls the plain function for each element, in chunks of at most 64 elements on the stack; it allocates no memory.

## Left out, with the reason

- SIMD kernels: parts 2 and 3. The feature `simd` is not added in this part; `forbid(unsafe_code)` stays.
- Batch forms of the other functions: see docs/benchmarks.md.
- Timing numbers: part 4.
