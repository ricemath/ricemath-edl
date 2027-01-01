# Perl C function coverage

The package adds these calls, with array references in the scalar argument order:

- `ballistic_entry_speed_batch(entry_speed, entry_angle, density, scale_height, ballistic_coefficient)`
- `convective_heat_flux_batch(density, speed, nose_radius, {calibration => key})`
- `canopy_diameter_batch(drag_area, drag_coefficient)`
- `descent_rate_batch(mass, gravity, density, drag_area)`
- `drag_area_for_rate_batch(mass, gravity, density, rate)`
- `filling_time_batch(fill_constant, nominal_diameter, speed)`
- `plasma_attenuation_db_per_m_batch(electron_density, frequency, collision_frequency, options)`
- `plasma_frequency_batch(electron_density, options)`
- `mixture_coefficient(keys, mass_fractions)`
- `within_deployment_limits(mach, dynamic_pressure_pa, limits)`
- `wind_drift(layer_heights_m, descent_rates_m_per_s, wind_east_m_per_s, wind_north_m_per_s)`
- `landing_ellipse(covariance_m2, k)`
- `is_blacked_out(electron_density, frequency, options)`

Blackout uses the C settings form for both package defaults and explicit settings;
this covers the two C blackout declarations with one Perl call. Plasma batch options
also accept settings. The Perl README specifies the record field names and units.

`perl/t/gaps.t` compares batch results against existing high precision scalar rows.
The largest measured relative difference in the replay checks was
5.58050752307779e-16 (tolerance 1e-12). Record and flag fixtures are generated through
the C ABI by `tools/oracle/perl_gaps.py`; these check Perl marshalling, rather than
independently checking the mathematics. The tests cover empty batches, invalid
values, unequal lengths, zero based bad indices, inclusive deployment boundaries,
calibration errors and custom settings. Repository fixtures are skipped with a
reason in the standalone CPAN archive.

No requested function was omitted. The Rust formulas and C header are unchanged.
No additional uncertainty or budget forms were introduced for these calls.
