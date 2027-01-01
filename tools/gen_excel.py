"""Writes excel/generated/ (specs.ts, functions.json, manifest.xml) from capi/include/ricemath_edl.h.

Usage: gen_excel.py          write the files
       gen_excel.py --check  exit 1 when a committed file differs
The table of plain, `_with` and `_u` calls comes from tools/gen_wasm_js.py (same rules, same argument
names from src/). The `_propagate` calls are read from the header here.
"""
import json
import pathlib
import re
import sys
from itertools import starmap

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import gen_wasm_js as W

ROOT = W.ROOT
OUT = ROOT / "excel" / "generated"
NAMESPACE = "RICEMATH.EDL"
GENERATED = "// Written by tools/gen_excel.py from capi/include/ricemath_edl.h; do not edit.\n"
FIXED = [  # the settings functions: id, description, parameters (name, kind, optional), result
    ("SETTINGS_DEFAULTS", "Go back to the built-in default settings.", [], "string"),
    ("SETTINGS_FROM_YAML", "Apply the text of a .yml settings file to the default settings. Gives the number of lines applied.",
     [("text", "string", False)], "number"),
    ("SETTINGS_FROM_ENV", "Apply the text of lines NAME=value with the names RICEMATH_EDL_* to the default settings. Gives the number of lines applied.",
     [("text", "string", False)], "number"),
    ("SETTINGS_SET", "Set one number of the default settings, with an optional standard deviation.",
     [("key", "string", False), ("value", "number", False), ("stdDev", "number", True)], "string"),
    ("SETTINGS_SET_FRACTION", "Set one number to an exact fraction, with zero standard deviation.",
     [("key", "string", False), ("numerator", "number", False), ("denominator", "number", False)], "string"),
    ("SETTINGS_VALIDATE", "Check that all current settings are finite and in range; gives true on success.", [], "boolean"),
    ("SETTINGS_YAML", "Write the default settings as .yml text.", [], "string"),
    ("SETTINGS_DESCRIBE", "A table of each setting: key, value, standard deviation and origin.", [], "matrix"),
]


def comments():
    """Maps a C function name to the comment line before it."""
    out, last = {}, ""
    for line in W.HEADER.read_text().splitlines():
        m = re.match(r"/\*\s*(.*?)\s*\*/\s*$", line)
        if m:
            last = m.group(1)
            continue
        m = re.match(r"int32_t (rm_edl_\w+)\(", line)
        if m:
            out[m.group(1)] = last
        last = ""
    return out


def propagate_calls():
    """Maps (module, base name) to (C name, lead) for each `_propagate` call with plain numbers."""
    out = {}
    for c, short, params in W.parse():
        mod = next((m for m in W.MODULES if short.startswith(m + "_")), None)
        if mod is None or not short.endswith("_propagate"):
            continue
        lead = None
        if params[0] == "const rm_edl_settings *settings":
            lead = "settings"
        elif params[0].startswith("const uint8_t *set_key"):
            lead = "key-first"
        if not any(p.startswith("const double *values") for p in params):
            continue
        out[(mod, short[len(mod) + 1:-len("_propagate")])] = (c, lead)
    return out


def snake(s):
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), s)


def specs():
    open_calls = []
    table = W.build_table(W.collect(open_calls), open_calls)
    props = propagate_calls()
    notes = comments()
    result = []
    for mod, fns in table.items():
        for fname, f in fns.items():
            base = snake(fname)
            c = f.get("base") or f.get("with") or f["u"]
            p = props.get((mod, base))
            leads = [f.get(k) for k in ("blead", "wlead", "ulead")] + [p[1] if p else None]
            result.append({
                "id": f"{mod}_{base}".upper(), "module": mod, "fn": fname, "args": f["args"],
                "out": "boolean" if f["out"] == "bool" else "number",
                "u": "u" in f, "propagate": p[0] if p else None, "plead": p[1] if p else None,
                "settings": any(leads), "describe": notes.get(c, "") or f"{mod} {base}",
            })
    return result


def functions_json(sp):
    def param(name, kind, optional=False, matrix=False, desc=""):
        d = {"name": name, "description": desc or name, "type": kind, "dimensionality": "matrix" if matrix else "scalar"}
        if optional:
            d["optional"] = True
        return d
    fns = []
    for s in sp:
        nums = [param(a, "number", matrix=True, desc=f"{a} (a number or a range)") for a in s["args"]]
        extra = [param("settings", "any", True, desc="a set key, or the text of .yml settings")] if s["settings"] else []
        res = {"type": "boolean" if s["out"] == "boolean" else "number", "dimensionality": "matrix"}
        fns.append({"id": s["id"], "name": s["id"], "description": s["describe"], "parameters": nums + extra, "result": res})
        if s["u"]:
            sds = [param(f"{a}_sd", "number", matrix=False, desc=f"standard deviation of {a}") for a in s["args"]]
            fns.append({"id": s["id"] + "_U", "name": s["id"] + "_U",
                        "description": s["describe"] + " With a standard deviation for each input; gives value, std_dev and note in one row.",
                        "parameters": [param(a, "number", desc=a) for a in s["args"]] + sds + extra,
                        "result": {"dimensionality": "matrix"}})
        if s["propagate"]:
            sds = [param(f"{a}_sd", "number", desc=f"standard deviation of {a}") for a in s["args"]]
            corr = [param("correlation", "any", True, True, "square range of correlations, or none")]
            fns.append({"id": s["id"] + "_PROPAGATE", "name": s["id"] + "_PROPAGATE",
                        "description": s["describe"] + " With correlation; gives value, std_dev, note and the gradient in one row.",
                        "parameters": [param(a, "number", desc=a) for a in s["args"]] + sds + corr + extra,
                        "result": {"dimensionality": "matrix"}})
    for fid, desc, params, res in FIXED:
        ps = list(starmap(param, params))
        out = {"dimensionality": "matrix"} if res == "matrix" else {"type": res, "dimensionality": "scalar"}
        fns.append({"id": fid, "name": fid, "description": desc, "parameters": ps, "result": out})
    return {"allowCustomDataForDataTypeAny": True, "functions": fns}


def specs_ts(sp):
    body = GENERATED + "import type { Spec } from '../src/types.ts';\n\nexport const SPECS: Spec[] = " + json.dumps(sp, indent=1) + ";\n"
    return body + "\nexport const FIXED_IDS: string[] = " + json.dumps([f[0] for f in FIXED]) + ";\n"


MANIFEST = """<?xml version="1.0" encoding="UTF-8"?>
<!-- Written by tools/gen_excel.py; do not edit. -->
<OfficeApp xmlns="http://schemas.microsoft.com/office/appforoffice/1.1"
           xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
           xmlns:bt="http://schemas.microsoft.com/office/officeappbasictypes/1.0"
           xmlns:ov="http://schemas.microsoft.com/office/taskpaneappversionoverrides"
           xsi:type="TaskPaneApp">
  <Id>6f1c2c1e-3b0d-4c52-9d5c-7a1f4d8e2b10</Id>
  <Version>0.1.0.0</Version>
  <ProviderName>ricemath</ProviderName>
  <DefaultLocale>en-US</DefaultLocale>
  <DisplayName DefaultValue="ricemath EDL"/>
  <Description DefaultValue="Entry, heating, plasma and parachute functions for Excel."/>
  <Hosts><Host Name="Workbook"/></Hosts>
  <DefaultSettings><SourceLocation DefaultValue="https://localhost:3000/taskpane.html"/></DefaultSettings>
  <Permissions>ReadWriteDocument</Permissions>
  <VersionOverrides xmlns="http://schemas.microsoft.com/office/taskpaneappversionoverrides" xsi:type="VersionOverridesV1_0">
    <Hosts>
      <Host xsi:type="Workbook">
        <AllFormFactors>
          <ExtensionPoint xsi:type="CustomFunctions">
            <Script><SourceLocation resid="Functions.Script.Url"/></Script>
            <Page><SourceLocation resid="Functions.Page.Url"/></Page>
            <Metadata><SourceLocation resid="Functions.Metadata.Url"/></Metadata>
            <Namespace resid="Functions.Namespace"/>
          </ExtensionPoint>
        </AllFormFactors>
      </Host>
    </Hosts>
    <Resources>
      <bt:Urls>
        <bt:Url id="Functions.Script.Url" DefaultValue="https://localhost:3000/dist/functions.js"/>
        <bt:Url id="Functions.Metadata.Url" DefaultValue="https://localhost:3000/generated/functions.json"/>
        <bt:Url id="Functions.Page.Url" DefaultValue="https://localhost:3000/taskpane.html"/>
      </bt:Urls>
      <bt:ShortStrings>
        <bt:String id="Functions.Namespace" DefaultValue="%s"/>
      </bt:ShortStrings>
    </Resources>
  </VersionOverrides>
</OfficeApp>
"""


def main():
    sp = specs()
    files = {
        OUT / "specs.ts": specs_ts(sp),
        OUT / "functions.json": json.dumps(functions_json(sp), indent=1) + "\n",
        OUT / "manifest.xml": MANIFEST % NAMESPACE,
    }
    if "--check" in sys.argv:
        bad = [str(p) for p, t in files.items() if not p.exists() or p.read_text() != t]
        if bad:
            print("gen_excel: differs: " + ", ".join(bad), file=sys.stderr)
        sys.exit(1 if bad else 0)
    OUT.mkdir(parents=True, exist_ok=True)
    for p, t in files.items():
        p.write_text(t)
    print(f"gen_excel: {len(sp)} functions")


if __name__ == "__main__":
    main()
