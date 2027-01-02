#!/bin/sh
# Gate of the Ada library: all warnings are errors; a missing tool is an error, never a skip.
set -eu
cd "$(dirname "$0")"
for tool in gprbuild gnat python3; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "ada/gate.sh: $tool is missing" >&2
        exit 1
    fi
done
python3 ../tools/gen_ada.py --check
python3 ../tools/gen_ada_random.py --check
gprbuild -q -p -P ricemath_edl.gpr
(cd tests && gprbuild -q -p -P ricemath_edl_tests.gpr)
mkdir -p ../target
./tests/bin/test_main | tee ../target/ada-test.out
if ! grep -q 'Failed Assertions: 0' ../target/ada-test.out || ! grep -q 'Unexpected Errors: 0' ../target/ada-test.out; then
    echo "ada/gate.sh: tests failed" >&2
    exit 1
fi
(cd examples && gprbuild -q -p -P example.gpr && ./bin/example > ../../target/ada-example.out)
diff examples/example.expected ../target/ada-example.out
tail -n 1 README.md | grep -qx '<!-- user-page -->'
python3 - <<'PY'
import pathlib
t = pathlib.Path("README.md").read_text()
for f in ("examples/example.adb", "examples/example.expected"):
    assert pathlib.Path(f).read_text() in t, f"README does not show {f}"
PY
