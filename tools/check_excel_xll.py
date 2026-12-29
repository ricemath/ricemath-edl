"""Checks excel-xll/: the coverage of the C header, the exports of the built add-in and the user page.

Usage: check_excel_xll.py [--dll <file.xll>]
The names come from capi/include/ricemath_edl.h; the script fails when it finds none.
"""
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import gen_excel_xll as gen

HAND = ["RM_EDL_SETTINGS_" + n for n in ("DEFAULTS", "FROM_FILE", "FROM_ENV", "SET_DEFAULT", "YAML", "DESCRIBE")]


def need(ok, message):
    if not ok:
        sys.exit("check_excel_xll: " + message)


def check_dll(dll, expected):
    run = subprocess.run(["x86_64-w64-mingw32-objdump", "-p", dll], capture_output=True, text=True, check=False)
    need(run.returncode == 0, "objdump failed: " + run.stderr)
    exported = set(re.findall(r"^\s*\[\s*\d+\](?:\s+\+base\[\s*\d+\])?(?:\s+[0-9a-fA-F]{4})?\s+(\w+)\s*$", run.stdout, re.M))
    for name in (*expected, "xlAutoOpen", "xlAutoClose", "xlAutoFree12"):
        need(name in exported, f"{name} is not exported by {dll}")


def main():
    plains, us, open_calls = gen.collect()
    need(plains and us, "no function found in the C header")
    ulist = (ROOT / "excel-xll/src/udf_u_list.h").read_text()
    plist = (ROOT / "excel-xll/src/udf_list.h").read_text()
    expected = []
    for module, base, _item in us:
        name = f"RM_EDL_{module.upper()}_{base.upper()}_U"
        expected.append(name)
        need(f'"{name}"' in ulist, f"{name} is not in udf_u_list.h")
    for module, base, *_rest in plains:
        name = f"RM_EDL_{module.upper()}_{base.upper()}"
        expected.append(name)
        need(f'"{name}"' in plist, f"{name} is not in udf_list.h")
    expected += HAND
    text = (ROOT / "excel-xll/README.md").read_text()
    for name in expected:
        need(f"`{name}`" in text, f"README.md does not describe {name}")
    for call in open_calls:
        need(call in text, f"README.md does not name the open call {call}")
    if "--dll" in sys.argv:
        check_dll(sys.argv[sys.argv.index("--dll") + 1], expected)
    print(f"check_excel_xll: {len(expected)} functions, {len(open_calls)} open calls")


main()
