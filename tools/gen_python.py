"""Write python/pyrmathedl/functions.py from capi/include/ricemath_edl.h and spec/functions/*.yaml.

Use `--check` to compare the committed file with the output (the gate does this).
A function is written when its plain form (or its `_u` form) takes only numbers, with the same
count as the Rust signature. The other forms are not written; the list is in docs/expansion/python-rs.md.
"""
import re
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_edl.h"
OUT = ROOT / "python/pyrmathedl/functions.py"
MODULES = ("entry", "heating", "plasma", "parachute")
# A calibration key that the plain Rust call uses when the caller names none (Rust `*_with` forms).
DEFAULT_KEYS = {"fay_riddell_heat_flux": "fay_riddell_1958",
                "radiative_heat_flux_venus": "venus_radiative"}


_EXACT = {"const double *values": "V", "const double *std_devs": "E",
          "const double *correlation": "R", "const rm_edl_measured_t *inputs": "I",
          "rm_edl_uncertain_t *out": "U", "rm_edl_detail_t *detail": "T"}


def kind_of(p: str) -> str:
    if p.startswith("const uint8_t *set_key"):
        return "K"
    if "rm_edl_settings *" in p:
        return "S"
    if p == "double *gradient":
        return "G"
    if p.startswith("double *out_"):
        return "O"
    if p.startswith("double "):
        return "D"
    return _EXACT.get(p, "X")


def kinds_of(params: str) -> str:
    items = [p.strip() for p in params.split(",")]
    # the length that follows a set key is part of the key (kind K)
    return "".join(kind_of(p) for i, p in enumerate(items)
                   if not (i and items[i - 1].startswith("const uint8_t *set_key")))


def parse_header():
    decls = {}
    comment = []
    for line in HEADER.read_text().splitlines():
        m = re.match(r"int32_t (rm_edl_\w+)\((.*)\);", line)
        if m:
            decls[m.group(1)] = (kinds_of(m.group(2)), " ".join(comment))
            comment = []
        elif line.startswith("/*"):
            comment.append(line.strip("/* ").strip())
        elif not line.strip():
            comment = []
    return decls


def read_spec(name):
    path = ROOT / "spec/functions" / f"{name}.yaml"
    if not path.exists():
        return None
    data = {}
    for line in path.read_text().splitlines():
        m = re.match(r"(\w+): (.*)", line)
        if m:
            data[m.group(1)] = m.group(2).strip().strip('"')
    sig = re.search(r"\((.*?)\)\s*->", data.get("signature", ""))
    names = []
    if sig:
        for part in sig.group(1).split(","):
            m = re.match(r"\s*(\w+): f64\s*$", part)
            if m:
                names.append(m.group(1))
    data["args"] = names
    return data


def example_rows():
    rows = {}
    for f in sorted((ROOT / "tests/data").glob("*.tsv")):
        for line in f.read_text().splitlines():
            cols = line.split("\t")
            if len(cols) >= 3 and not line.startswith("#") and cols[0] not in rows:
                rows[cols[0]] = cols[1]
    return rows


def signature_parts(fn, spec, u, p, plain, needs_key):
    default = DEFAULT_KEYS.get(fn) if needs_key and any("K" not in k for _, k in plain) else None
    req = needs_key and default is None
    kw = ["settings: Settings | None = None"] if any("S" in k for k in (u, p)) else []
    if needs_key:
        kw.append("calibration: str" + ("" if req else " | None = None"))
    kw.append("correlation: Matrix | None = None")
    if req:  # a keyword without default must come first
        kw.sort(key=lambda t: not t.startswith("calibration"))
    return default, kw


def docstring(fn, spec, summary, example, needs_key):
    nin = len(spec["args"])
    call_ex = f"{fn}({', '.join(example.split(',') if example else ['1.0'] * nin)})"
    doc = [summary, "", f"Formula: {spec.get('formula', '')}", f"Units: {spec.get('units', '')}",
           f"Range: {spec.get('range', '')}",
           f"Source: {spec.get('citation', '')}", "",
           "A plain number gives a float. An argument with `std_dev` (a `Measured` or an",
           "`Uncertain`) gives an `Uncertain` with value, std_dev and warning; `correlation=`",
           "takes the matrix of the inputs.", "",
           f"Example: {call_ex}"]
    if needs_key:
        doc.insert(-2, "`calibration=` is the key of a calibration set.")
    text = []
    for line in doc:
        text += textwrap.wrap(line, 92, subsequent_indent="    ") or [""]
    text = [t.replace("\\", "\\\\").replace('"""', "'\'\''") for t in text]
    return "\n    ".join(text).rstrip()


def function_text(sym, decls, examples):
    """The text of one function, or (None, name) when it is not written."""
    m = re.fullmatch(rf"rm_edl_({'|'.join(MODULES)})_(\w+)_u", sym)
    if not m:
        return None, None
    fn = m.group(2)
    base = f"rm_edl_{m.group(1)}_{fn}"
    u, p = decls[sym][0], decls.get(base + "_propagate", ("X", ""))[0]
    plain = [(s, decls[s][0]) for s in (base + "_with", base) if s in decls]
    spec = read_spec(fn)
    if spec is None or "X" in u + p or any("X" in k for _, k in plain) or not spec["args"]:
        return None, fn
    nin = len(spec["args"])
    plain = [(s, k) for s, k in plain if k.count("D") == nin]
    nout = 2 if "refractive_index" in fn else 1
    needs_key = "K" in u
    default, kw = signature_parts(fn, spec, u, p, plain, needs_key)
    args = ", ".join(f"{a}: float" for a in spec["args"])
    ret = "complex | tuple[Uncertain, Uncertain]" if nout == 2 else "float | Uncertain"
    summary = decls.get(base, ("", ""))[1] or spec.get("formula", "")
    dd = docstring(fn, spec, summary, examples.get(fn), needs_key)
    spec_d = {"name": fn, "nin": nin, "nout": nout, "plain": plain, "u": (sym, u),
              "p": (base + "_propagate", p), "default_key": default}
    params = ", ".join(spec["args"])
    uses_settings = "settings" if any(k.startswith("settings") for k in kw) else "None"
    text = (f'_SPECS["{fn}"] = {spec_d!r}\n\n\ndef {fn}({args}, *, {", ".join(kw)}) -> {ret}:\n'
            f'    """{dd}\n    """\n'
            f'    return _call(_SPECS["{fn}"], ({params},), {uses_settings}, '
            f'{"calibration" if needs_key else "None"}, correlation)\n')
    batch = batch_text(fn, base, decls, spec, default)
    return text + (("\n\n" + batch) if batch else ""), fn


def batch_text(fn, base, decls, spec, default):
    """The `<name>_batch` function, when the C header has the batch symbol."""
    sym = base + "_batch"
    if sym not in decls:
        return None
    line = next(x for x in HEADER.read_text().splitlines() if f" {sym}(" in x)
    found = re.match(r".*?\((.*)\);", line)
    assert found, line
    params = found.group(1)
    uses_settings = "rm_edl_settings *" in params
    uses_key = "set_key" in params
    names = spec["args"]
    kw = ["settings: Settings | None = None"] if uses_settings else []
    if uses_key:
        kw.append("calibration: str" + ("" if default is None else " | None = None"))
        kw.sort(key=lambda t: not t.startswith("calibration") if default is None else 0)
    args = ", ".join(f"{a}: Column" for a in names)
    star = ", *, " + ", ".join(kw) if kw else ""
    doc = textwrap.fill(f"Array form of `{fn}`: each argument is a list, an `array.array` or any "
                        "object with the buffer protocol (a NumPy array works). The result is an "
                        "`array.array('d')`. A bad row raises the error with its `index`.",
                        88, subsequent_indent="    ")
    cols = ", ".join(names)
    return (f'def {fn}_batch({args}{star}) -> array[float]:\n    """{doc}\n    """\n'
            f'    return _call_batch("{sym}", {tuple(names)!r}, ({cols},), '
            f'{"settings" if uses_settings else "None"}, '
            f'{"calibration" if uses_key else "None"}'
            f'{"" if default is None or not uses_key else " or " + repr(default)}, '
            f'{uses_settings}, {uses_key})\n')


# Record calls have no scalar uncertainty ABI. Their marshalling lives with the call runtime.
STRUCTURED = {
    "mixture_coefficient": (
        "components: Sequence[tuple[str, float]]", "Measured",
        "_mixture_call(components)",
        "Gas calibration keys and mass fractions; returns Measured(value, std_dev)."),
    "within_deployment_limits": (
        "mach: float, dynamic_pressure: float, limits: DeploymentLimits", "LimitCheck",
        "_limits_call(mach, dynamic_pressure, limits)",
        "Mach and pressure in Pa against caller limits; returns individual flags and all."),
    "wind_drift": (
        ("layer_heights: Sequence[float], descent_rates: Sequence[float], "
         "wind_east: Sequence[float], wind_north: Sequence[float]"), "WindDrift",
        "_drift_call((layer_heights, descent_rates, wind_east, wind_north))",
        "Layer heights in m, descent rates and winds in m/s; returns drift in m and time in s."),
    "landing_ellipse": (
        "covariance: Matrix, k: float", "LandingEllipse", "_ellipse_call(covariance, k)",
        "A 2 by 2 covariance in m^2 and dimensionless k; returns half axes, angle and share."),
    "is_blacked_out": (
        "electron_density: float, frequency: float, *, settings: Settings | None = None", "bool",
        "_blackout_call(electron_density, frequency, settings)",
        "Electron density in 1/m^3 and frequency in Hz; returns a blackout flag."),
}


def structured_text() -> list[str]:
    """Generate the record and flag wrappers using their function specifications."""
    body = []
    for name, (args, result, call, summary) in STRUCTURED.items():
        spec = read_spec(name)
        assert spec is not None, name
        doc = (f"{summary}\n\n    Units: {spec['units']}\n"
               f"    Source: {spec['citation']}\n"
               f"    Example: see python/README.md for {name}.\n")
        body.append(f'def {name}({args}) -> {result}:\n    """{doc}    """\n'
                    f'    return {call}\n')
    return body


def main():
    decls = parse_header()
    examples = example_rows()
    body, names, skipped = structured_text(), list(STRUCTURED), []
    for sym in sorted(decls):
        text, fn = function_text(sym, decls, examples)
        if text and fn:
            body.append(text)
            names.append(fn)
            if f"def {fn}_batch(" in text:
                names.append(fn + "_batch")
        elif fn:
            skipped.append(fn)
    head = ['"""Generated by tools/gen_python.py from capi/include/ricemath_edl.h. Do not edit."""',
            "from __future__ import annotations", "",
            "from array import array", "from collections.abc import Sequence", "",
            "from ._batch import call_batch as _call_batch",
            "from ._call import DeploymentLimits, LandingEllipse, LimitCheck, Uncertain, WindDrift",
            "from ._call import blackout_call as _blackout_call",
            "from ._call import call as _call",
            "from ._call import drift_call as _drift_call",
            "from ._call import ellipse_call as _ellipse_call",
            "from ._call import limits_call as _limits_call",
            "from ._call import mixture_call as _mixture_call",
            "from .core import Measured, Settings",
            "",
            "Matrix = Sequence[Sequence[float]]", "Column = object  # a list, array.array or buffer object", "", "_SPECS: dict[str, dict] = {}", "",
            "__all__ = ["]
    head += [f'    "{n}",' for n in sorted(names)]
    text = "\n".join(head + ["]\n\n"]) + "\n\n".join(body)
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text() != text:
            sys.exit("python/pyrmathedl/functions.py differs from tools/gen_python.py output")
        return
    OUT.write_text(text)
    print(f"{len(names)} functions; not written: {', '.join(skipped)}")


if __name__ == "__main__":
    main()
