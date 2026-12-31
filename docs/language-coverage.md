# Language coverage

Each language folder of this library has the functions of the C header, with the names of that language.
When a language does not have a function, the table below gives the reason that the user can read.
A function that is not in the table and is not written yet is in `tools/language_gaps/LANGUAGE.txt`, one sorted function name per line.
A language with no gaps has no file.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base
does not have the file, `git rm` it), then run the same command. Never join both sides:
this brings back lines of finished functions.

| language | function | reason |
| --- | --- | --- |
| matlab | entry_ballistic_entry_speed_batch | the name is ricemath.edl.ballistic_entry_speed with array inputs |
| matlab | heating_convective_heat_flux_batch | the name is ricemath.edl.convective_heat_flux with array inputs |
| matlab | heating_radiative_equilibrium_temperature | the name is ricemath.edl.radiative_equilibrium_temperature |
| matlab | parachute_canopy_diameter_batch | the name is ricemath.edl.canopy_diameter with array inputs |
| matlab | parachute_descent_rate_batch | the name is ricemath.edl.descent_rate with array inputs |
| matlab | parachute_drag_area_for_rate_batch | the name is ricemath.edl.drag_area_for_rate with array inputs |
| matlab | parachute_filling_time_batch | the name is ricemath.edl.filling_time with array inputs |
| matlab | parachute_opening_load_g | the name is ricemath.edl.opening_load_g |
| matlab | plasma_critical_electron_density | the name is ricemath.edl.critical_electron_density |
| matlab | plasma_debye_length | the name is ricemath.edl.debye_length |
| matlab | plasma_electron_density | the name is ricemath.edl.electron_density |
| matlab | plasma_ionization_fraction | the name is ricemath.edl.ionization_fraction |
| matlab | plasma_is_blacked_out | the name is ricemath.edl.is_blacked_out |
| matlab | plasma_layer_attenuation_db | the name is ricemath.edl.layer_attenuation_db |
| matlab | plasma_plasma_attenuation_db_per_m | the name is ricemath.edl.plasma_attenuation_db_per_m |
| matlab | plasma_plasma_attenuation_db_per_m_batch | the name is ricemath.edl.plasma_attenuation_db_per_m with array inputs |
| matlab | plasma_plasma_frequency | the name is ricemath.edl.plasma_frequency |
| matlab | plasma_plasma_frequency_batch | the name is ricemath.edl.plasma_frequency with array inputs |
| matlab | plasma_plasma_refractive_index | the name is ricemath.edl.plasma_refractive_index |
