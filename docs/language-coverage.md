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
