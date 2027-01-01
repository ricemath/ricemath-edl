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
| ada | entry_ballistic_entry_speed_batch | an array call is a loop over the scalar function in Ada, which has the same result for each element and no unchecked array pointer |
| ada | heating_convective_heat_flux_batch | an array call is a loop over the scalar function in Ada, which has the same result for each element and no unchecked array pointer |
| ada | parachute_canopy_diameter_batch | an array call is a loop over the scalar function in Ada, which has the same result for each element and no unchecked array pointer |
| ada | parachute_descent_rate_batch | an array call is a loop over the scalar function in Ada, which has the same result for each element and no unchecked array pointer |
| ada | parachute_drag_area_for_rate_batch | an array call is a loop over the scalar function in Ada, which has the same result for each element and no unchecked array pointer |
| ada | parachute_filling_time_batch | an array call is a loop over the scalar function in Ada, which has the same result for each element and no unchecked array pointer |
| ada | plasma_plasma_attenuation_db_per_m_batch | an array call is a loop over the scalar function in Ada, which has the same result for each element and no unchecked array pointer |
| ada | plasma_plasma_frequency_batch | an array call is a loop over the scalar function in Ada, which has the same result for each element and no unchecked array pointer |
| ada | settings_set_fraction | Settings_Type holds Long_Float entries and no exact ratio, so a fraction num/den is rounded at once; the exact value stays in Rust |
| ada | settings_set_named | Settings_Type holds numeric entries only and has no set field; a calibration set is chosen by its key in each call |
| ada | settings_info | the entry record has text fields of the C boundary (key, unit, citation, locator, text) that an Ada record without a buffer owner cannot hold; Describe gives the same lines as one String |
| ada | settings_apply_yaml | the config text keeps exact fractions and set names that Settings_Type cannot hold, so Ada cannot read the text without loss |
| ada | settings_yaml | the config text keeps exact fractions and set names that Settings_Type cannot hold, so Ada cannot write the same text |
| ada | settings_fingerprint | the fingerprint is a hash of the config text of Rust, which Ada does not write (see settings_yaml) |
| excel | entry_ballistic_entry_speed_batch | the name is RICEMATH.EDL.ENTRY_BALLISTIC_ENTRY_SPEED (range inputs, with scalar broadcasting) |
| excel | heating_convective_heat_flux_batch | the name is RICEMATH.EDL.HEATING_CONVECTIVE_HEAT_FLUX (range inputs, with scalar broadcasting) |
| excel | heating_fay_riddell_heat_flux_with | the name is RICEMATH.EDL.HEATING_FAY_RIDDELL_HEAT_FLUX (optional final settings argument) |
| excel | heating_mixture_coefficient | The WebAssembly JavaScript bridge accepts scalar numeric inputs and one set key; it cannot marshal the C array of species-key pointers and mass fractions. |
| excel | heating_radiative_equilibrium_temperature_with | the name is RICEMATH.EDL.HEATING_RADIATIVE_EQUILIBRIUM_TEMPERATURE (optional final settings argument) |
| excel | heating_radiative_heat_flux_venus_with | the name is RICEMATH.EDL.HEATING_RADIATIVE_HEAT_FLUX_VENUS (optional final settings argument) |
| excel | parachute_canopy_diameter_batch | the name is RICEMATH.EDL.PARACHUTE_CANOPY_DIAMETER (range inputs, with scalar broadcasting) |
| excel | parachute_descent_rate_batch | the name is RICEMATH.EDL.PARACHUTE_DESCENT_RATE (range inputs, with scalar broadcasting) |
| excel | parachute_drag_area_for_rate_batch | the name is RICEMATH.EDL.PARACHUTE_DRAG_AREA_FOR_RATE (range inputs, with scalar broadcasting) |
| excel | parachute_filling_time_batch | the name is RICEMATH.EDL.PARACHUTE_FILLING_TIME (range inputs, with scalar broadcasting) |
| excel | parachute_landing_ellipse | The WebAssembly JavaScript bridge has no marshaller for the C landing-ellipse result record; the scalar worksheet adapter cannot return that record. |
| excel | parachute_opening_load_g_with | the name is RICEMATH.EDL.PARACHUTE_OPENING_LOAD_G (optional final settings argument) |
| excel | parachute_wind_drift | The WebAssembly JavaScript bridge has no marshaller for the C wind-drift result record and its parallel layer arrays. |
| excel | parachute_within_deployment_limits | The WebAssembly JavaScript bridge has no marshaller for the C deployment-limits input record and limit-check output record. |
| excel | plasma_critical_electron_density_with | the name is RICEMATH.EDL.PLASMA_CRITICAL_ELECTRON_DENSITY (optional final settings argument) |
| excel | plasma_debye_length_with | the name is RICEMATH.EDL.PLASMA_DEBYE_LENGTH (optional final settings argument) |
| excel | plasma_electron_density_with | the name is RICEMATH.EDL.PLASMA_ELECTRON_DENSITY (optional final settings argument) |
| excel | plasma_ionization_fraction_with | the name is RICEMATH.EDL.PLASMA_IONIZATION_FRACTION (optional final settings argument) |
| excel | plasma_is_blacked_out_with | the name is RICEMATH.EDL.PLASMA_IS_BLACKED_OUT (optional final settings argument) |
| excel | plasma_layer_attenuation_db_with | the name is RICEMATH.EDL.PLASMA_LAYER_ATTENUATION_DB (optional final settings argument) |
| excel | plasma_plasma_attenuation_db_per_m_batch | the name is RICEMATH.EDL.PLASMA_PLASMA_ATTENUATION_DB_PER_M (range inputs, with scalar broadcasting) |
| excel | plasma_plasma_attenuation_db_per_m_with | the name is RICEMATH.EDL.PLASMA_PLASMA_ATTENUATION_DB_PER_M (optional final settings argument) |
| excel | plasma_plasma_frequency_batch | the name is RICEMATH.EDL.PLASMA_PLASMA_FREQUENCY (range inputs, with scalar broadcasting) |
| excel | plasma_plasma_frequency_with | the name is RICEMATH.EDL.PLASMA_PLASMA_FREQUENCY (optional final settings argument) |
| excel | plasma_plasma_refractive_index_with | The C call writes separate real and imaginary output buffers; the WebAssembly JavaScript scalar bridge supplies only one output buffer, so its worksheet name cannot represent this two-output ABI. |
| excel | settings_apply_yaml | the name is Settings.applyYaml(text) |
| excel | settings_default | the name is new Settings() |
| excel | settings_fingerprint | the name is Settings.fingerprint() |
| excel | settings_get | the name is Settings.get(key) |
| excel | settings_info | Settings in the WebAssembly JavaScript bridge exposes numeric values and YAML, but has no decoder for the C setting-info record containing string pointers and lengths. |
| excel | settings_info_count | The WebAssembly JavaScript bridge does not expose the C setting-info catalogue or its count; SETTINGS_DESCRIBE lists serialized values and origins rather than that catalogue. |
| excel | settings_set_named | the name is Settings.setNamed(key, setKey) |
| excel-xll | *_batch | A worksheet function takes one value in each cell; a batch call takes arrays of values and writes an array of results, and a cell cannot hold an array argument or result of this form. The scalar function of each pair is in the folder. |
| excel-xll | plasma_plasma_refractive_index_with | The call gives two results (real and imaginary part) in two output arguments; a cell holds one value. The uncertain form `RM_EDL_PLASMA_PLASMA_REFRACTIVE_INDEX_U` gives the pair as a row. |
| excel-xll | settings_fingerprint | The call needs a settings handle that stays between calls, and a worksheet function has no state of this kind; the folder passes the settings as YAML text in each call. |
| excel-xll | settings_get | The call reads a key of a settings handle that stays between calls; a worksheet function has no such handle. The folder gives the YAML text with RM_EDL_SETTINGS_YAML. |
| excel-xll | settings_set | The call changes a settings handle in place; a worksheet function has no handle that stays between calls, and a formula must not change state. |
| excel-xll | settings_set_fraction | The call changes a settings handle in place; a worksheet function has no handle that stays between calls, and a formula must not change state. |
| excel-xll | settings_set_named | The call changes a settings handle in place; a worksheet function has no handle that stays between calls, and a formula must not change state. |
| excel-xll | settings_validate | The call checks a settings handle that stays between calls; a worksheet function has no such handle. A wrong YAML text gives #VALUE! in each function that takes settings. |
| go | settings_apply_yaml | the name is `Settings.ApplyYAML` |
| go | settings_fingerprint | the name is `Settings.Fingerprint` |
| go | settings_info_count | the name is `len(SettingsInfo())` |
| go | settings_yaml | the name is `Settings.YAML` |
<<<<<<< HEAD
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
=======
| r | entry_ballistic_entry_speed_batch | the name is ballistic_entry_speed() (numeric vectors, with scalar recycling) |
| r | heating_convective_heat_flux_batch | the name is convective_heat_flux() (numeric vectors, with scalar recycling) |
| r | heating_radiative_equilibrium_temperature | the name is radiative_equilibrium_temperature() (optional settings argument) |
| r | parachute_canopy_diameter_batch | the name is canopy_diameter() (numeric vectors, with scalar recycling) |
| r | parachute_descent_rate_batch | the name is descent_rate() (numeric vectors, with scalar recycling) |
| r | parachute_drag_area_for_rate_batch | the name is drag_area_for_rate() (numeric vectors, with scalar recycling) |
| r | parachute_filling_time_batch | the name is filling_time() (numeric vectors, with scalar recycling) |
| r | parachute_opening_load_g | the name is opening_load_g() (optional settings argument) |
| r | plasma_critical_electron_density | the name is critical_electron_density() (optional settings argument) |
| r | plasma_debye_length | the name is debye_length() (optional settings argument) |
| r | plasma_electron_density | the name is electron_density() (optional settings argument) |
| r | plasma_ionization_fraction | the name is ionization_fraction() (optional settings argument) |
| r | plasma_is_blacked_out | the name is is_blacked_out() (optional settings argument) |
| r | plasma_layer_attenuation_db | the name is layer_attenuation_db() (optional settings argument) |
| r | plasma_plasma_attenuation_db_per_m | the name is plasma_attenuation_db_per_m() (optional settings argument) |
| r | plasma_plasma_attenuation_db_per_m_batch | the name is plasma_attenuation_db_per_m() (numeric vectors, with scalar recycling) |
| r | plasma_plasma_frequency | the name is plasma_frequency() (optional settings argument) |
| r | plasma_plasma_frequency_batch | the name is plasma_frequency() (numeric vectors, with scalar recycling) |
| r | plasma_plasma_refractive_index | the name is plasma_refractive_index() (optional settings argument) |
>>>>>>> 9a795a4bd496df5afe4f045be746e53a41adeb32
