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
| excel-xll | *_batch | A worksheet function takes one value in each cell; a batch call takes arrays of values and writes an array of results, and a cell cannot hold an array argument or result of this form. The scalar function of each pair is in the folder. |
| excel-xll | plasma_plasma_refractive_index_with | The call gives two results (real and imaginary part) in two output arguments; a cell holds one value. The uncertain form `RM_EDL_PLASMA_PLASMA_REFRACTIVE_INDEX_U` gives the pair as a row. |
| excel-xll | settings_fingerprint | The call needs a settings handle that stays between calls, and a worksheet function has no state of this kind; the folder passes the settings as YAML text in each call. |
| excel-xll | settings_get | The call reads a key of a settings handle that stays between calls; a worksheet function has no such handle. The folder gives the YAML text with RM_EDL_SETTINGS_YAML. |
| excel-xll | settings_set | The call changes a settings handle in place; a worksheet function has no handle that stays between calls, and a formula must not change state. |
| excel-xll | settings_set_fraction | The call changes a settings handle in place; a worksheet function has no handle that stays between calls, and a formula must not change state. |
| excel-xll | settings_set_named | The call changes a settings handle in place; a worksheet function has no handle that stays between calls, and a formula must not change state. |
| excel-xll | settings_validate | The call checks a settings handle that stays between calls; a worksheet function has no such handle. A wrong YAML text gives #VALUE! in each function that takes settings. |
