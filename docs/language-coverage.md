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
| go | settings_apply_yaml | the name is `Settings.ApplyYAML` |
| go | settings_fingerprint | the name is `Settings.Fingerprint` |
| go | settings_info_count | the name is `len(SettingsInfo())` |
| go | settings_yaml | the name is `Settings.YAML` |
