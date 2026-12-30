# Language parity: each language has the functions of the C header; the C library exports the header names; the C page runs.
step "languages: functions of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/debug/libricemath_edl_capi.so

step "C page: complete programs of docs/c-api.md"
python3 -I tools/check_c_page.py target/debug/libricemath_edl_capi.a
