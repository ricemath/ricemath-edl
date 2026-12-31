# Assistant descriptions, example values and word search questions (tools/check_assistant.py).
step "Python: assistant descriptions and search questions"
PYRMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" PYTHONPATH=python python3 tools/check_assistant.py pyrmathedl --self-test
PYRMATHEDL_LIB="$PWD/target/debug/libricemath_edl_capi.so" PYTHONPATH=python python3 tools/check_assistant.py pyrmathedl
