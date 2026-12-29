"""Writes wasm/js/functions.js from capi/include/ricemath_edl.h and the argument names of src/.

Usage: gen_wasm_js.py          write the file
       gen_wasm_js.py --check  exit 1 when the committed file differs
Calls with arrays, structs or integers are not in the table; the list is in the file header.
"""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_edl.h"
OUT = ROOT / "wasm" / "js" / "functions.js"
DTS = ROOT / "wasm" / "js" / "functions.d.ts"
MODULES = ("entry", "heating", "plasma", "parachute")


def camel(s):
    p = s.split("_")
    return p[0] + "".join(x[:1].upper() + x[1:] for x in p[1:])


def rust_args(module, name):
    text = (ROOT / "src" / f"{module}.rs").read_text()
    m = re.search(r"pub fn " + re.escape(name) + r"\s*\(([^)]*)\)", text)
    if not m:
        return None
    out = []
    for part in re.split(r",\s*", m.group(1).strip()):
        if not part:
            continue
        n, t = part.split(":", 1)
        if not t.strip().startswith("&"):
            out.append(n.strip())
    return out


def parse():
    text = " ".join(l for l in HEADER.read_text().splitlines() if not l.startswith("/*"))
    for m in re.finditer(r"int32_t (rm_edl_(\w+?))\(([^)]*)\);", text):
        yield m.group(1), m.group(2), [p.strip() for p in m.group(3).split(",")]


OUT_KINDS = (("double *out", "f64"), ("int32_t *out", "bool"), ("rm_edl_uncertain_t *out", "u"))
IGNORED = ("rm_edl_detail_t *detail",)


def classify_one(p, st):
    """Updates the state for one parameter; returns the extra items to skip, or None when unsupported."""
    if p == "const rm_edl_settings *settings":
        st["lead"] = "settings"
    elif p.startswith("const uint8_t *set_key"):
        st["lead"] = "key-first" if not st["doubles"] else "key-last"
        return 1
    elif p in IGNORED:
        pass
    elif p == "const rm_edl_measured_t *inputs":
        st["doubles"].append("*")
    elif p.startswith("double ") and "*" not in p:
        st["doubles"].append(p.split()[-1])
    else:
        kind = next((k for pre, k in OUT_KINDS if p.startswith(pre)), None)
        if kind is None:
            return None
        st["out"] = kind
    return 0


def classify(params):
    """Returns (kind, doubles, out) or None when a type is not supported."""
    st = {"lead": None, "doubles": [], "out": None}
    i = 0
    while i < len(params):
        skip = classify_one(params[i], st)
        if skip is None:
            return None
        i += 1 + skip
    if st["out"] is None:
        return None
    return st["lead"], st["doubles"], st["out"]


def collect(open_calls):
    funcs = {}
    for c, short, params in parse():
        mod = next((m for m in MODULES if short.startswith(m + "_")), None)
        if mod is None:
            continue
        name = short[len(mod) + 1:]
        cl = classify(params)
        if cl is None:
            open_calls.append(short)
            continue
        lead, doubles, out = cl
        e = funcs.setdefault((mod, re.sub(r"_(with|u)$", "", name)), {})
        if out == "u":
            e.update(u=c, ulead=lead)
        elif name.endswith("_with"):
            e.update({"with": c, "wlead": lead, "n": len(doubles), "out": out})
        else:
            e.update(base=c, n=len(doubles), out=out, blead=lead)
    return funcs


def build_table(funcs, open_calls):
    table = {}
    for (mod, name), e in sorted(funcs.items()):
        names = rust_args(mod, name)
        if "base" not in e and "with" not in e:
            if "u" not in e or names is None:
                open_calls.append(f"{mod}_{name}_u")
                continue
            e["n"] = len(names)
            e["out"] = "f64"
        if names is None or len(names) != e["n"]:
            sys.exit(f"gen_wasm_js: argument names of {mod}::{name} do not match ({names}, {e['n']})")
        keys = ("out", "base", "with", "blead", "wlead", "u", "ulead")
        entry = {"args": [camel(a) for a in names]}
        entry.update({k: e[k] for k in keys if e.get(k)})
        table.setdefault(mod, {})[camel(name)] = entry
    return table


def dts_text(table):
    dts = ["// Written by tools/gen_wasm_js.py; do not edit.",
           "import type { Num, Uncertain, Extra } from './index.js';"]
    for mod, fns in table.items():
        dts.append(f"export interface {mod.capitalize()}Api {{")
        for fname, f in fns.items():
            ret = "boolean" if f["out"] == "bool" else "number"
            for t, r in (("number", ret), ("Num", "Uncertain")):
                if t == "Num" and "u" not in f:
                    continue
                args = f["args"]
                obj = "; ".join(f"{a}: {t}" for a in args)
                pos = ", ".join(f"{a}: {t}" for a in args)
                dts.append(f"  {fname}(args: {{ {obj} }} & Extra): {r};")
                dts.append(f"  {fname}({pos}, extra?: string | Extra | Settings): {r};")
        dts.append("}")
    dts.append("import type { Settings } from './index.js';")
    dts.append("export interface Api { " + "; ".join(f"{m}: {m.capitalize()}Api" for m in table) + " }")
    return "\n".join(dts) + "\n"


def main():
    open_calls = []
    table = build_table(collect(open_calls), open_calls)
    body = ("// Written by tools/gen_wasm_js.py; do not edit.\n"
            "// Not in the table (arrays, structs, batch, propagate, budget): " + ", ".join(sorted(open_calls)) + "\n"
            "export const TABLE = " + json.dumps(table, indent=1) + ";\n")
    dbody = dts_text(table)
    if "--check" in sys.argv:
        same = OUT.exists() and OUT.read_text() == body and DTS.exists() and DTS.read_text() == dbody
        sys.exit(0 if same else 1)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(body)
    DTS.write_text(dbody)
    print(f"gen_wasm_js: {sum(len(v) for v in table.values())} functions, {len(open_calls)} calls open")


if __name__ == "__main__":
    main()
