"""Write ada/tests/random_cases.adb: the calls of the random-input test of ada/.

The test reads a table of tools/random_check.py. This file maps a function name of the
table to the Ada call: plain functions and `_u` forms that the C header shows with double
inputs and one result. The list comes from capi/include/ricemath_edl.h and from the
specs in ada/src/; nothing is typed by hand. Use --check to fail when the file differs.
"""
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parent.parent
out_path = root / "ada/tests/random_cases.adb"
header = (root / "capi/include/ricemath_edl.h").read_text()
specs = {p.stem.split("-", 1)[1]: p.read_text().lower()
         for p in (root / "ada/src").glob("ricemath_edl-*.ads")}


def camel(text: str) -> str:
    """Title-case each word of a snake_case name."""
    return "_".join(w.capitalize() for w in text.split("_"))


protos = dict(re.findall(r"int32_t rm_edl_(\w+)\(([^)]*)\);", header))
plain = {}
for name, params in protos.items():
    parts = [p.strip() for p in params.split(",")]
    if len(parts) < 3 or not parts[-1].startswith("rm_edl_detail_t *"):
        continue
    out = parts[-2]
    kind = "flag" if out.startswith("int32_t *") else "real" if out.startswith("double *") else None
    ins = parts[:-2]
    if kind and all(re.fullmatch(r"double \w+", p) for p in ins):
        plain[name] = (len(ins), kind)


def ada_name(name: str) -> tuple[str, str] | None:
    """Return the Ada module and function of a C name, or None when the spec has none."""
    for module in sorted(specs, key=len, reverse=True):
        if name.startswith(module + "_"):
            fn = name[len(module) + 1:]
            if re.search(r"\bfunction " + re.escape(fn) + r"\b", specs[module]):
                return camel(module), camel(fn)
    return None


cases = []
for name in sorted(plain):
    n, kind = plain[name]
    target = ada_name(name)
    if target:
        cases.append((name, n, kind, target, False))
    uname = name + "_u"
    shape = re.fullmatch(r"const rm_edl_measured_t \*inputs,[^,]*,[^,]*", protos.get(uname, ""))
    if shape and ada_name(uname):
        cases.append((uname, n, kind, ada_name(uname), True))

lines = [
    "--  Written by tools/gen_ada_random.py. Do not edit.",
    "with Ricemath_Edl;          use Ricemath_Edl;",
]
lines.extend(f"with Ricemath_Edl.{mod};" for mod in sorted({c[3][0] for c in cases}))
lines += [
    "with Random_Support;        use Random_Support;",
    "",
    "package body Random_Cases is",
    "",
    "   procedure Dispatch (Name : String; Found : out Boolean) is",
    "   begin",
    "      Found := True;",
    "      if False then",
    "         null;",
]
for name, n, kind, (mod, fn), is_u in cases:
    base = name[:-2] if is_u else name
    call = f"Ricemath_Edl.{mod}.{fn}"
    plain = ada_name(base)
    if is_u and plain is None:
        continue
    lines.extend((f'      elsif Name = "{name}" then', "            declare"))
    if is_u:
        margs = ", ".join(f"M ({i})" for i in range(1, n + 1))
        pargs = ", ".join(f"M ({i}).Value" for i in range(1, n + 1))
        if plain is None:
            continue
        pmod, pfn = plain
        lines += [
            f"               U : constant Uncertain_Result := {call} ({margs});",
            f"               P : constant Result := Ricemath_Edl.{pmod}.{pfn} ({pargs});",
            "            begin",
            "               Check_Uncertain (U, P);",
        ]
    else:
        dargs = ", ".join(f"D ({i})" for i in range(1, n + 1))
        lines += [
            f"               R : constant Result := {call} ({dargs});",
            "            begin",
            f"               Check_Plain (R, {'Flag' if kind == 'flag' else 'Real'});",
        ]
    lines += ["            end;"]
lines += [
    "      else",
    "         Found := False;",
    "      end if;",
    "   end Dispatch;",
    "",
    "end Random_Cases;",
    "",
]
text = "\n".join(lines)
if "--check" in sys.argv:
    if not out_path.exists() or out_path.read_text() != text:
        sys.exit("ada/tests/random_cases.adb differs: run tools/gen_ada_random.py")
else:
    out_path.write_text(text)
