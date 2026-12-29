"""Writes capi/include/ricemath_edl.h from the exports of capi/src/lib.rs.

Usage: gen_capi.py          write the header
       gen_capi.py --check  exit 1 when the committed header differs
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "capi" / "src" / "lib.rs"
FORMS = ROOT / "capi" / "src" / "forms.rs"
BATCH = ROOT / "capi" / "src" / "batch.rs"
OUT = ROOT / "capi" / "include" / "ricemath_edl.h"

SCALARS = {"i32": "int32_t", "i64": "int64_t", "u32": "uint32_t", "u64": "uint64_t",
           "usize": "size_t", "f64": "double"}


def ctype(rust):
    rust = rust.strip()
    m = re.fullmatch(r"\*(const|mut) (.+)", rust)
    if m:
        inner = m.group(2).strip()
        const = "const " if m.group(1) == "const" else ""
        if inner.startswith("*"):
            return f"{ctype(inner).rstrip()}{const}*"
        if inner == "Settings":
            base = "rm_edl_settings"
        elif inner in SCALARS:
            base = SCALARS[inner]
        elif inner == "u8":
            base = "uint8_t"
        elif inner.startswith("RmEdl"):
            base = to_c_name(inner)
        else:
            sys.exit(f"gen_capi: unknown pointer type {rust}")
        return f"{const}{base} *"
    if rust in SCALARS:
        return SCALARS[rust] + " "
    sys.exit(f"gen_capi: unknown type {rust}")


def to_c_name(rust):
    return re.sub(r"(?<!^)([A-Z])", r"_\1", rust).lower() + "_t"


def doc_before(lines, i):
    out = []
    j = i - 1
    while j >= 0 and (lines[j].startswith("///") or lines[j].startswith("#[")):
        if lines[j].startswith("///"):
            out.append(lines[j][3:].strip())
        j -= 1
    return list(reversed(out))


def comment(doc, indent=""):
    return "".join(f"{indent}/* {d} */\n" for d in doc)


def parse_struct(lines, i):
    fields = []
    k = i + 1
    while lines[k] != "}":
        if lines[k].strip().startswith("///"):
            k += 1
            continue
        f = re.match(r"\s+pub (\w+): (.+),$", lines[k])
        if f is None:
            sys.exit(f"gen_capi: cannot read field {lines[k]}")
        fields.append((f.group(1), ctype(f.group(2))))
        k += 1
    return k, fields


def parse_func(lines, i):
    j = i + 1
    sig = ""
    while True:
        sig += lines[j].strip() + " "
        if "{" in lines[j]:
            break
        j += 1
    m = re.search(r"extern \"C\" fn (rm_edl_\w+)\((.*?)\)\s*->\s*(\w+)\s*\{", sig)
    if not m:
        sys.exit(f"gen_capi: cannot read {sig}")
    args = []
    for a in [x for x in m.group(2).split(",") if x.strip()]:
        n, t = a.split(":", 1)
        args.append(ctype(t) + n.strip())
    return (doc_before(lines, i), m.group(1), ctype(m.group(3)).strip(), args)


def scan(lines):
    consts, structs, funcs = [], [], []
    i = 0
    while i < len(lines):
        line = lines[i]
        m = re.match(r"pub const (RM_EDL_\w+): i32 = (\d+);", line)
        if m:
            consts.append((doc_before(lines, i), m.group(1), m.group(2)))
        m = re.match(r"pub struct (RmEdl\w+) \{", line)
        if m and any(x.startswith("#[repr(C)]") for x in lines[max(0, i - 4):i]):
            end, fields = parse_struct(lines, i)
            structs.append((doc_before(lines, i), m.group(1), fields))
            i = end
        if line.startswith("#[unsafe(no_mangle)]"):
            funcs.append(parse_func(lines, i))
        i += 1
    return consts, structs, funcs


HEAD = (
    "/* ricemath_edl.h: C interface of ricemath-edl. Written by tools/gen_capi.py; do not edit. */\n",
    "#ifndef RICEMATH_EDL_H\n#define RICEMATH_EDL_H\n\n",
    "#include <stddef.h>\n#include <stdint.h>\n\n",
    "#ifdef __cplusplus\nextern \"C\" {\n#endif\n\n",
    (
        "/* The settings are an opaque block of the caller: rm_edl_settings_size() bytes,\n"
        "   aligned to rm_edl_settings_align(). Texts are (pointer, length) pairs, UTF-8, no NUL.\n"
        "   Each function returns a status; 0 is success. After an error the outputs are unchanged. */\n"
        "typedef struct rm_edl_settings rm_edl_settings;\n\n"
    ),
)


def build():
    consts, structs, funcs = scan(SRC.read_text().splitlines() + forms_rs().splitlines() + BATCH.read_text().splitlines())
    h: list[str] = list(HEAD)
    for doc, name, val in consts:
        h.append(comment(doc) + f"#define {name} {val}\n")
    h.append("\n")
    for doc, name, fields in structs:
        h.append(comment(doc) + "typedef struct {\n")
        for fname, ft in fields:
            h.append(f"  {ft}{fname};\n")
        h.append(f"}} {to_c_name(name)};\n\n")
    for doc, name, ret, args in funcs:
        h.append(comment(doc) + f"{ret} {name}({', '.join(args) if args else 'void'});\n\n")
    h.append("#ifdef __cplusplus\n}\n#endif\n\n#endif\n")
    return "".join(h)


# The one table of the uncertain forms: (module, function, lead argument, number of inputs, outputs).
# Lead: "" none, "settings" the settings block, "convective", "fay_riddell" and "venus" a set key.
# Each row gives the exports `rm_edl_<module>_<function>_u` and `_propagate`. A test of
# capi/tests/uncertain.rs compares the table (`FORMS` in capi/src/forms.rs) with the crate.
TABLE = [
    ("entry", "ballistic_coefficient", "", 3, 1),
    ("entry", "ballistic_entry_speed", "", 5, 1),
    ("entry", "ballistic_peak_deceleration", "", 3, 1),
    ("entry", "ballistic_peak_deceleration_g", "settings", 3, 1),
    ("entry", "ballistic_peak_density", "", 3, 1),
    ("entry", "ballistic_peak_speed", "", 1, 1),
    ("entry", "glide_speed", "", 6, 1),
    ("entry", "glide_range", "", 4, 1),
    ("heating", "convective_heat_flux", "convective", 3, 1),
    ("heating", "convective_heat_flux_enthalpy", "convective", 4, 1),
    ("heating", "fay_riddell_heat_flux", "fay_riddell", 10, 1),
    ("heating", "radiative_equilibrium_temperature", "settings", 2, 1),
    ("heating", "newtonian_velocity_gradient", "", 4, 1),
    ("heating", "radiative_heat_flux_venus", "venus", 3, 1),
    ("heating", "ablated_mass_per_area", "", 2, 1),
    ("heating", "recession_depth", "", 3, 1),
    ("heating", "shock_standoff_ratio", "", 3, 1),
    ("parachute", "descent_rate", "", 4, 1),
    ("parachute", "drag_area_for_rate", "", 4, 1),
    ("parachute", "canopy_diameter", "", 2, 1),
    ("parachute", "filling_time", "", 3, 1),
    ("parachute", "opening_load", "", 4, 1),
    ("parachute", "opening_load_g", "settings", 5, 1),
    ("plasma", "ionization_fraction", "settings", 4, 1),
    ("plasma", "electron_density", "settings", 4, 1),
    ("plasma", "plasma_frequency", "settings", 1, 1),
    ("plasma", "critical_electron_density", "settings", 1, 1),
    ("plasma", "debye_length", "settings", 2, 1),
    ("plasma", "plasma_attenuation_db_per_m", "settings", 3, 1),
    ("plasma", "layer_attenuation_db", "settings", 4, 1),
    ("plasma", "plasma_refractive_index", "settings", 3, 2),
]

LEAD_ARGS = {
    "": "",
    "settings": "settings: *const Settings,\n",
    "convective": "set_key: *const u8,\nset_key_len: usize,\n",
    "fay_riddell": "set_key: *const u8,\nset_key_len: usize,\n",
    "venus": "set_key: *const u8,\nset_key_len: usize,\n",
}
LEAD_PREP = {
    "": "",
    "settings": "let s = settings_ref(settings)?;\n",
    "convective": "let s = convective_set(set_key, set_key_len)?;\n",
    "fay_riddell": "only_set(set_key, set_key_len, FAY_RIDDELL_1958.key)?;\n",
    "venus": "only_set(set_key, set_key_len, VENUS_RADIATIVE.key)?;\n",
}
LEAD_REF = {
    "": "", "settings": "s, ", "convective": "&s, ",
    "fay_riddell": "&FAY_RIDDELL_1958, ", "venus": "&VENUS_RADIATIVE, ",
}


def forms_rs():
    o = [
        "//! Written by `tools/gen_capi.py` from its table; do not edit.\n",
        "//! The `_u` and `_propagate` exports of the uncertain forms.\n\n",
        '#![expect(clippy::multiple_unsafe_ops_per_block, reason = "each export is one C call with its pointer checks")]\n\n',
        "use super::{\n    FAY_RIDDELL_1958, RmEdlDetail, RmEdlMeasured, RmEdlUncertain, Settings, VENUS_RADIATIVE, array_in,\n    convective_set, corr_in, grad_out, guard, heating, measured_in, need, only_set, parachute, plasma, put,\n    settings_ref,\n};\nuse ricemath_edl::entry;\n\n",
        "/// The exports of this file: `module.function`, one for each row of the table.\n",
        "pub const FORMS: &[&str] = &[\n",
    ]
    for mod, fn, *_ in TABLE:
        o.append(f'    "{mod}.{fn}",\n')
    o.append("];\n\n")
    for mod, fn, lead, n, outs in TABLE:
        sym = f"rm_edl_{mod}_{fn}"
        args = ", ".join(f"m[{i}]" for i in range(n))
        outty = "*mut RmEdlUncertain"
        what = "two results (real, imaginary)" if outs == 2 else "one result"
        o.append(
            f"/// `{mod}::{fn}_u`: `inputs` has {n} `RmEdlMeasured` (value and standard deviation), "
            f"in the order of the plain call. Writes {what} to `out`; a warning is a field of the result.\n"
            "#[unsafe(no_mangle)]\n"
            f"pub unsafe extern \"C\" fn {sym}_u(\n{LEAD_ARGS[lead]}inputs: *const RmEdlMeasured,\n"
            f"out: {outty},\ndetail: *mut RmEdlDetail,\n) -> i32 {{\n"
            "// SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.\n"
            "unsafe { guard(detail, || {\nneed(out)?;\n"
            f"{LEAD_PREP[lead]}let m = measured_in::<{n}>(inputs)?;\n"
            f"let r = {mod}::{fn}_u({LEAD_REF[lead]}{args})?;\n"
        )
        if outs == 2:
            o.append("put(out, r.0.into())?;\nput(out.add(1), r.1.into())\n")
        else:
            o.append("put(out, r.into())\n")
        o.append("}) }\n}\n\n")
        gdoc = f"{outs * n} doubles" if outs == 2 else f"{n} doubles"
        o.append(
            f"/// `{mod}::{fn}_propagate`: `values` and `std_devs` have {n} doubles; `correlation` has "
            f"{n * n} doubles row by row, or is null for no correlation. Writes the result to `out` "
            f"and the gradient to `gradient` ({gdoc}{', first the real part' if outs == 2 else ''}).\n"
            "#[unsafe(no_mangle)]\n"
            f"pub unsafe extern \"C\" fn {sym}_propagate(\n{LEAD_ARGS[lead]}values: *const f64,\n"
            "std_devs: *const f64,\ncorrelation: *const f64,\n"
            f"out: {outty},\ngradient: *mut f64,\ndetail: *mut RmEdlDetail,\n) -> i32 {{\n"
            "// SAFETY: the pointers are checked by the helpers; validity is the promise of the caller.\n"
            "unsafe { guard(detail, || {\nneed(out)?;\nneed(gradient)?;\n"
            f"{LEAD_PREP[lead]}let v = array_in::<{n}>(values)?;\nlet d = array_in::<{n}>(std_devs)?;\n"
            f"let c = corr_in::<{n}>(correlation)?;\n"
            f"let r = {mod}::{fn}_propagate({LEAD_REF[lead]}&v, &d, c.as_ref())?;\n"
        )
        if outs == 2:
            o.append(
                "put(out, r[0].output.into())?;\nput(out.add(1), r[1].output.into())?;\n"
                f"grad_out(gradient, &r[0].gradient)?;\ngrad_out(gradient.add({n}), &r[1].gradient)\n"
            )
        else:
            o.append("put(out, r.output.into())?;\ngrad_out(gradient, &r.gradient)\n")
        o.append("}) }\n}\n\n")
    return "".join(o).rstrip("\n") + "\n"


def squash(t):
    return "".join(t.split()).replace(",", "")


def main():
    text = build()
    if "--check" in sys.argv:
        if not FORMS.exists() or squash(FORMS.read_text()) != squash(forms_rs()):
            sys.exit("gen_capi: capi/src/forms.rs differs; run tools/gen_capi.py and cargo fmt")
        if not OUT.exists() or OUT.read_text() != text:
            sys.exit("gen_capi: capi/include/ricemath_edl.h differs; run tools/gen_capi.py")
        print("gen_capi: header is current")
    else:
        OUT.parent.mkdir(parents=True, exist_ok=True)
        OUT.write_text(text)
        FORMS.write_text(forms_rs())


main()
