"""Draw C scalar cases, compare number forms, and write portable replay tables.

Only the Python standard library is required. See docs/random-input-check.md.
"""

from __future__ import annotations

import argparse
import contextlib
import csv
import ctypes
import importlib.util
import io
import math
import os
import random
import re
import secrets
import struct
import sys
from dataclasses import dataclass, replace
from pathlib import Path
from typing import TYPE_CHECKING, Any, Protocol

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence
    from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
PREFIX = "rm_edl_"
F32_RELATIVE_LIMIT = 1e-4
EXACT_RELATIVE_LIMIT = 1e-9
EXACT_ABSOLUTE_LIMIT = 1e-12
MAX_ATTEMPTS = 20
DEFAULT_COUNT = 200
Value = float | int | tuple[float, float] | tuple[int, int]
PRIMITIVES = {
    "double": ctypes.c_double, "float": ctypes.c_float,
    "int8_t": ctypes.c_int8, "uint8_t": ctypes.c_uint8,
    "int16_t": ctypes.c_int16, "uint16_t": ctypes.c_uint16,
    "int32_t": ctypes.c_int32, "uint32_t": ctypes.c_uint32,
    "int64_t": ctypes.c_int64, "uint64_t": ctypes.c_uint64,
    "int": ctypes.c_int, "unsigned int": ctypes.c_uint,
    "long": ctypes.c_long, "unsigned long": ctypes.c_ulong,
    "size_t": ctypes.c_size_t,
}


class Measured(ctypes.Structure):
    """C measured-number layout."""

    _fields_ = [("value", ctypes.c_double), ("std_dev", ctypes.c_double)]


class Uncertain(ctypes.Structure):
    """C uncertain result, including its trailing warning metadata."""

    _fields_ = [
        ("value", ctypes.c_double), ("std_dev", ctypes.c_double),
        ("warning_kind", ctypes.c_int32), ("warning_input", ctypes.c_void_p),
        ("warning_input_len", ctypes.c_size_t),
    ]


class Ratio(ctypes.Structure):
    """A pair of signed 64-bit integers."""

    _fields_ = [("numerator", ctypes.c_int64), ("denominator", ctypes.c_int64)]


@dataclass(frozen=True)
class Parameter:
    """A named numeric parameter with its C type and table kind."""

    name: str
    ctype: str
    kind: str


@dataclass(frozen=True)
class Export:
    """A supported C prototype; detail pointers are ABI metadata."""

    name: str
    inputs: tuple[Parameter, ...]
    output: Parameter
    result_type: str
    parameters: tuple[str, ...]
    packed: bool = False
    plain_name: str = ""

    @property
    def base(self) -> str:
        """Return the corresponding plain function name."""
        return self.plain_name or self.name

    @property
    def form(self) -> str:
        """Return the number form or an empty string for plain calls."""
        return self.name[len(self.base):].lstrip("_")


class Backend(Protocol):
    """A library call boundary, replaceable by the self-test."""

    def call(self, export: Export, values: list[Value]) -> tuple[int, Value]:
        """Return status and numeric result."""
        ...


def number_kind(ctype: str) -> str:
    """Classify supported C number types; unknown types stay unsupported."""
    special = {"rm_edl_measured_t": "u", "rm_edl_uncertain_t": "u",
               "rm_edl_ratio_t": "r"}
    if ctype in special:
        return special[ctype]
    if ctype in PRIMITIVES:
        return {"double": "d", "float": "f"}.get(ctype, "i")
    return ""


def parse_parameters(parameters: tuple[str, ...]) -> tuple[list, list, list]:
    """Split a prototype into numeric inputs, outputs, and exclusion reasons."""
    inputs, outputs, reasons = [], [], []
    for raw in parameters:
        match = re.fullmatch(r"(.+?)\s*\b(\w+)", raw)
        if match is None:
            reasons.append(f"unparsed parameter {raw}")
            continue
        ctype, arg = match.groups()
        ctype = ctype.strip()
        if ctype == "rm_edl_detail_t *" and arg == "detail":
            continue
        kind = number_kind(ctype)
        if kind:
            inputs.append(Parameter(arg, ctype, kind))
        elif ctype.endswith("*") and arg.startswith("out"):
            out_type = ctype[:-1].strip()
            if number_kind(out_type):
                outputs.append(Parameter(arg, out_type, number_kind(out_type)))
            else:
                reasons.append(f"other output structure or buffer: {raw}")
        else:
            reasons.append(f"array, text, settings, or other structure: {raw}")
    return inputs, outputs, reasons


def parse_header(text: str) -> tuple[dict[str, Export], dict[str, str]]:
    """Account for every prototype, accepting only known scalar ABIs."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    prototypes = re.findall(r"^([\w *]+?)\s*\b(rm_edl_\w+)\(([^;]*)\);", text, re.MULTILINE)
    exports, excluded = {}, {}
    for result_type, full, arguments in prototypes:
        name = full.removeprefix(PREFIX)
        parameters = tuple(p.strip() for p in arguments.split(",") if p.strip() != "void")
        inputs, outputs, reasons = parse_parameters(parameters)
        direct = number_kind(result_type.strip())
        if not outputs and direct and not any("*" in p for p in parameters):
            outputs = [Parameter("return", result_type.strip(), direct)]
        if len(outputs) != 1:
            reasons.append("requires exactly one numeric result")
        if reasons:
            excluded[name] = "; ".join(reasons)
        else:
            exports[name] = Export(name, tuple(inputs), outputs[0], result_type.strip(),
                                   parameters)
    # The C uncertainty ABI packs measured numbers in a fixed-length array.
    for name in list(excluded):
        base = exports.get(name.removesuffix("_u")) if name.endswith("_u") else None
        expected = ("const rm_edl_measured_t *inputs", "rm_edl_uncertain_t *out",
                    "rm_edl_detail_t *detail")
        proto = next((p for _, full, p in prototypes if full == PREFIX + name), "")
        if base and tuple(p.strip() for p in proto.split(",")) == expected:
            inputs = tuple(Parameter(p.name, "rm_edl_measured_t", "u") for p in base.inputs)
            exports[name] = Export(name, inputs, Parameter("out", "rm_edl_uncertain_t", "u"),
                                   "int32_t", expected, packed=True)
            del excluded[name]
    if not prototypes:
        message = "C header contains no prototypes"
        raise ValueError(message)
    for name, export in list(exports.items()):
        candidate = re.sub(r"_(f32|u|ratio|i64)$", "", name)
        if candidate != name and candidate in exports:
            exports[name] = replace(export, plain_name=candidate)
    return exports, excluded


def rows(path: Path) -> list[dict[str, str]]:
    """Read a tab-separated list, ignoring comment lines."""
    if not path.exists():
        return []
    with path.open(encoding="utf-8") as stream:
        return list(csv.DictReader((line for line in stream if line.strip()
                                    and not line.startswith("#")),
                                   delimiter="\t"))


def number_form_examples(paths: list[Path]) -> tuple[dict, dict]:
    """Read example columns and per-form implementation modes."""
    examples, modes = {}, {}
    for path in paths:
        for row in rows(path):
            name = row["function"].replace("::", "_").removeprefix(PREFIX)
            if row.get("example"):
                examples[name] = [float(v.strip()) for v in row["example"].split(",")]
            for form in ("f32", "ratio", "i64"):
                if row.get(form):
                    modes[name + "_" + form] = row[form]
    return examples, modes


def input_sources(root: Path) -> tuple[dict, dict, dict]:
    """Read ordered range overrides, examples, and documented comparison modes."""
    ranges, examples, modes = {}, {}, {}
    range_rows = [r for path in sorted((root / "tools/random_inputs.d").glob("ranges*.tsv"))
                  for r in rows(path)]
    for row in range_rows:
        key = (row["function"], row["input"])
        if key in ranges:
            message = f"duplicate range: {key}"
            raise ValueError(message)
        if row["kind"] not in {"real", "log", "integer"}:
            message = f"unknown range kind: {row['kind']}"
            raise ValueError(message)
        ranges[key] = row
    paths = [root / "docs/number-forms.tsv", *sorted((root / "docs/number-forms").glob("*.tsv"))]
    examples, modes = number_form_examples(paths)
    for path in sorted((root / "spec/functions").glob("*.yaml")):
        match = re.search(r"^example:\s*\[([^\]]+)\]", path.read_text(), re.MULTILINE)
        if match:
            examples.setdefault(path.stem, [float(v) for v in match[1].split(",")])
    return ranges, examples, modes


def f32(value: float) -> float:
    """Round once to IEEE binary32, retaining overflow as signed infinity."""
    try:
        return struct.unpack(">f", struct.pack(">f", value))[0]
    except OverflowError:
        return math.copysign(math.inf, value)


def cell(kind: str, value: Value) -> str:
    """Serialize a typed number without losing its bits."""
    if kind == "u":
        assert isinstance(value, tuple)
        return "u:" + cell("d", value[0]) + "," + cell("d", value[1])
    if kind == "r":
        assert isinstance(value, tuple)
        return f"r:{value[0]}/{value[1]}"
    assert not isinstance(value, tuple)
    if kind == "i":
        return f"i:{int(value)}"
    fmt = ">d" if kind == "d" else ">f"
    return kind + ":" + struct.pack(fmt, value).hex()


def nominal(value: Value, kind: str = "") -> float:
    """Extract a scalar, a measured nominal value, or a ratio quotient."""
    if kind == "r":
        assert isinstance(value, tuple)
        return value[0] / value[1]
    return float(value[0]) if isinstance(value, tuple) else float(value)


class Library:
    """Bind only parsed functions; unknown signatures never reach ctypes."""

    def __init__(self, path: Path) -> None:
        """Require a real shared library; a missing library is an error."""
        self.library = ctypes.CDLL(str(path.resolve()))
        self.types = PRIMITIVES | {"rm_edl_measured_t": Measured,
                      "rm_edl_uncertain_t": Uncertain, "rm_edl_ratio_t": Ratio}

    def call(self, export: Export, values: list[Value]) -> tuple[int, Value]:
        """Invoke the declared C ABI and unpack its single numeric result."""
        function = getattr(self.library, PREFIX + export.name)
        output_type = self.types[export.output.ctype]
        output = output_type()
        args, argtypes = [], []
        if export.packed:
            measured = []
            for value in values:
                assert isinstance(value, tuple)
                measured.append(Measured(*value))
            args.append((Measured * len(values))(*measured))
            argtypes.append(ctypes.POINTER(Measured))
        else:
            for param, value in zip(export.inputs, values, strict=True):
                ctype = self.types[param.ctype]
                args.append(ctype(*value) if isinstance(value, tuple) else ctype(value))
                argtypes.append(ctype)
        direct = export.output.name == "return"
        if not direct:
            args.append(ctypes.byref(output))
            argtypes.append(ctypes.POINTER(output_type))
            if export.parameters[-1].endswith("*detail"):
                args.append(None)
                argtypes.append(ctypes.c_void_p)
        function.argtypes = argtypes
        function.restype = self.types[export.result_type]
        result = function(*args)
        if direct:
            if export.output.kind not in {"u", "r"}:
                return 0, result
            output, result = result, 0
        if export.output.kind == "u":
            return result, (output.value, output.std_dev)
        if export.output.kind == "r":
            return result, (output.numerator, output.denominator)
        return result, output.value


@dataclass
class Run:
    """The run report and typed table, kept apart from its destination file."""

    seed: int
    lines: list[str]
    table: list[str]
    failures: int = 0
    functions: int = 0
    count: int = 0

    def failure(self, name: str, inputs: list[Value], actual: Value,
                expected: Value, limit: float) -> None:
        """Record a reproducible diagnostic with decimal values and binary bits."""
        def describe(value: Value) -> str:
            if isinstance(value, tuple):
                return "(" + ",".join(describe(v) for v in value) + ")"
            return f"{value:.17g}[{cell('d', float(value))}]"
        actual_value = (actual[0] / actual[1] if name.endswith("_ratio")
                        and isinstance(actual, tuple) else nominal(actual))
        difference = abs(actual_value - nominal(expected))
        self.failures += 1
        self.lines.append(f"seed {self.seed} {name} inputs={','.join(map(describe, inputs))} "
                          f"actual={describe(actual)} expected={describe(expected)} "
                          f"difference={difference:.17g} limit={limit:.17g}")

    def finish(self) -> int:
        """Print a stable summary and return the process exit code."""
        print(f"random check: seed {self.seed}")
        print("\n".join(self.lines))
        if self.failures:
            print(f"random check: {self.failures} failures; repeat with "
                  f"RICEMATH_RANDOM_SEED={self.seed}")
            return 1
        print(f"random check: {len(self.table)} cases, {self.functions} functions, 0 failures")
        return 0


def sample_range(rule: dict[str, str], param: Parameter, rng: random.Random) -> float | int:
    """Draw one scalar from a validated explicit range."""
    low, high = float(rule["low"]), float(rule["high"])
    if not math.isfinite(low + high) or low > high:
        message = f"invalid range for {param.name}"
        raise ValueError(message)
    if rule["kind"] == "integer" or param.kind == "i":
        return rng.randint(math.ceil(low), math.floor(high))
    if rule["kind"] == "log":
        return math.exp(rng.uniform(math.log(low), math.log(high)))
    return rng.uniform(low, high)


def draw_inputs(export: Export, rng: random.Random, sources: tuple) -> list[Value] | None:
    """Draw from ranges first, then an example; preserve integer examples."""
    ranges, examples, _ = sources
    example = examples.get(export.base, examples.get(export.base.split("_", 1)[-1]))
    values = []
    for index, param in enumerate(export.inputs):
        rule = ranges.get((export.name, param.name), ranges.get((export.base, param.name)))
        if rule:
            value = sample_range(rule, param, rng)
        elif example is not None and index < len(example):
            value = int(example[index]) if param.kind == "i" else (
                example[index] * math.exp(rng.uniform(math.log(1 / 4), math.log(4))))
        else:
            return None
        if param.kind == "u":
            value = (value, abs(value) * 10 ** rng.uniform(-6, -2))
        elif param.kind == "r":
            value = (rng.randint(1, 1000) * (-1 if value < 0 else 1),
                     rng.randint(1, 1000))
        elif export.form == "i64":
            value = rng.randint(1, 1000) * (-1 if value < 0 else 1)
        elif param.kind == "f" or export.form == "f32":
            value = f32(value)
        values.append(value)
    return values


def compare_form(backend: Backend, export: Export, exports: dict[str, Export],
                 case: tuple[Sequence[Value], Value], mode: str) -> tuple[bool, Value, float]:
    """Compare a form with a fresh plain call at exactly its nominal inputs."""
    values, result = case
    allowed = {"f32": {"rounded", "native"}, "ratio": {"rounded", "exact"},
               "i64": {"rounded", "exact"}, "u": {"rounded"}, "": {"rounded"}}
    if mode not in allowed[export.form]:
        message = f"unsupported comparison mode {mode} for {export.name}"
        raise ValueError(message)
    plain = exports.get(export.base)
    if plain is None or plain.name == export.name:
        return math.isfinite(nominal(result)), result, 0.0
    scalars = [nominal(v, p.kind) for p, v in zip(export.inputs, values, strict=True)]
    inputs: list[Value] = [int(v) if p.kind == "i" else v
                           for p, v in zip(plain.inputs, scalars, strict=True)]
    status, expected = backend.call(plain, inputs)
    if status:
        return False, math.nan, 0.0
    expected = nominal(expected)
    actual = nominal(result, export.output.kind)
    if export.form == "f32" and mode == "native":
        limit = F32_RELATIVE_LIMIT * abs(expected)
        return math.isfinite(actual) and abs(actual - expected) <= limit, expected, limit
    if export.form in {"ratio", "i64"} and mode == "exact":
        limit = max(EXACT_ABSOLUTE_LIMIT, EXACT_RELATIVE_LIMIT * abs(expected))
        return math.isfinite(actual) and abs(actual - expected) <= limit, expected, limit
    if export.form == "f32":
        expected = f32(expected)
    same = cell(export.output.kind if export.output.kind in {"f", "d"} else "d", actual)
    good = same == cell(export.output.kind if export.output.kind in {"f", "d"} else "d",
                        float(expected))
    if export.form == "u":
        assert isinstance(result, tuple)
        good = good and math.isfinite(result[1]) and result[1] >= 0
    return good and math.isfinite(actual), expected, 0.0


def exercise(backend: Backend, exports: dict[str, Export], seed: int, count: int,
             sources: tuple) -> Run:
    """Draw at most twenty candidates per case and compare every available form."""
    ranges, examples, modes, findings = sources
    sources = (ranges, examples, modes)
    rng = random.Random(seed)
    run = Run(seed, [f"open findings: {len(findings)}"], [])
    missing = []
    for name, export in sorted(exports.items()):
        if name in findings or export.base in findings:
            continue
        completed = 0
        for _ in range(count):
            values = None
            status, result = 0, 0.0
            for _attempt in range(MAX_ATTEMPTS):
                values = draw_inputs(export, rng, sources)
                if values is None:
                    break
                status, result = backend.call(export, values)
                if status == 0:
                    break
            else:
                run.failure(name, values or [], status, 0, 0)
                continue
            if values is None:
                missing.append(name)
                break
            completed += 1
            good, expected, limit = compare_form(backend, export, exports, (values, result),
                                                  sources[2].get(name, "rounded"))
            if not good:
                run.failure(name, values, result, expected, limit)
            cells = [cell(p.kind, v) for p, v in zip(export.inputs, values, strict=True)]
            run.table.append("\t".join([name, *cells, cell(export.output.kind, result)]))
        run.functions += completed > 0
    run.lines.append(f"no inputs: {len(missing)}" + (" " + " ".join(missing) if missing else ""))
    if not run.table:
        run.failure("table", [], 0, 1, 0)
    return run


MPMATH_VERSION = "1.3.0"
MISSING_MPMATH = f"MISSING TOOL: mpmath (version {MPMATH_VERSION})"


@dataclass(frozen=True)
class Reference:
    """One line of tools/random_reference.d/: an independent calculation or `none`."""

    function: str
    function_call: Any  # callable taking mpmath numbers; None for a `none` line
    relative: float
    absolute: float
    reason: str = ""


def load_mpmath(
    importer: Callable[[str], ModuleType] = importlib.import_module,
) -> ModuleType:
    """Return mpmath 1.3.0 or raise ImportError; a missing tool is never a skip."""
    try:
        module = importer("mpmath")
    except ImportError:
        raise ImportError(MISSING_MPMATH) from None
    if module.__version__ != MPMATH_VERSION:
        raise ImportError(MISSING_MPMATH)
    return module


def resolve_callable(module: ModuleType, spec: str) -> Callable[..., object]:
    """Resolve `name`, `name[key]` (an item) or `name(key)` (a factory call)."""
    match = re.fullmatch(r"(\w+)(?:\[(\w+)\]|\((\w+)\))?", spec)
    if match is None:
        message = f"bad callable {spec}"
        raise ValueError(message)
    found = getattr(module, match[1])
    if match[2]:
        return found[match[2]]
    return found(match[3]) if match[3] else found


def load_references(root: Path) -> dict[str, tuple[Reference, tuple[str, ...]]]:
    """Read every PROGRAM.tsv; import each program as a module, so it writes no file."""
    refs: dict[str, tuple[Reference, tuple[str, ...]]] = {}
    modules: dict[str, Any] = {}
    for path in sorted((root / "tools/random_reference.d").glob("*.tsv")):
        for row in rows(path):
            name = row["function"]
            if name in refs:
                message = f"duplicate reference line: {name}"
                raise ValueError(message)
            if row["program"] == "none":
                if not row["callable"].strip():
                    message = f"none line of {name} has no reason"
                    raise ValueError(message)
                refs[name] = (Reference(name, None, 0.0, 0.0, row["callable"]), ())
                continue
            program = root / "tools/oracle" / row["program"]
            if row["program"] not in modules:
                spec = importlib.util.spec_from_file_location("ref_" + program.stem, program)
                if spec is None or spec.loader is None:
                    message = f"cannot import {program}"
                    raise ValueError(message)
                module = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(module)
                modules[row["program"]] = module
            call = resolve_callable(modules[row["program"]], row["callable"])
            refs[name] = (Reference(name, call, float(row["relative_limit"]),
                                    float(row["absolute_limit"] or 0)),
                          tuple(row["args"].split(",")))
    return refs


@dataclass(frozen=True)
class ReferenceSetup:
    """What a reference run needs besides the seed and the count."""

    backend: Backend
    exports: dict
    sources: tuple
    refs: dict
    mpmath: Any


def reference_cases(setup: ReferenceSetup, export: Export, entry: tuple,
                    rng: random.Random, run: Run) -> int:
    """Draw and compare the cases of one function; return how many completed."""
    reference, order = entry
    ranges, examples, modes, _ = setup.sources
    names = [p.name for p in export.inputs]
    done = 0
    values: list[Value] = []
    status = 0
    for _ in range(run.count):
        for _attempt in range(MAX_ATTEMPTS):
            drawn = draw_inputs(export, rng, (ranges, examples, modes))
            if drawn is None:
                message = f"no inputs for {export.name}"
                raise ValueError(message)
            values = drawn
            status, result = setup.backend.call(export, values)
            if status == 0:
                break
        else:
            run.failure(export.name, values, status, 0, 0)
            continue
        by_name = dict(zip(names, values, strict=True))
        with setup.mpmath.workdps(50):
            expected = float(reference.function_call(
                *[setup.mpmath.mpf(by_name[n]) for n in order]))
        limit = max(reference.absolute, reference.relative * abs(expected))
        actual = nominal(result)
        if not (math.isfinite(actual) and abs(actual - expected) <= limit):
            run.failure(export.name, values, actual, expected, limit)
        done += 1
        run.table.append(export.name)
    return done


def reference_run(setup: ReferenceSetup, seed: int, count: int, *, complete: bool) -> Run:
    """Compare the Rust result with the mpmath result at 50 digits for new inputs."""
    findings = setup.sources[3]
    rng = random.Random(seed)
    run = Run(seed, [], [])
    run.count = count
    counts = {"reference": 0, "none": 0, "no line": 0}
    open_lines = []
    for name, export in sorted(setup.exports.items()):
        if export.plain_name or name in findings:
            continue
        entry = setup.refs.get(name)
        if entry is None:
            counts["no line"] += 1
            if complete:
                run.failures += 1
                open_lines.append(f"no line in tools/random_reference.d/: {name}")
            continue
        reference, order = entry
        if reference.function_call is None:
            counts["none"] += 1
            continue
        if sorted(order) != sorted(p.name for p in export.inputs):
            message = f"argument names of {name} differ from the C header"
            raise ValueError(message)
        counts["reference"] += 1
        run.functions += reference_cases(setup, export, entry, rng, run) > 0
    summary = (f"reference: {counts['reference']} functions, none: {counts['none']}, "
               f"no line: {counts['no line']}, open findings: {len(findings)}")
    run.lines[:0] = [summary, *open_lines]
    return run


def self_test_reference(backend: Backend, exports: dict, sources: tuple) -> int:
    """Prove that a wrong reference exits 1 with full diagnostics, and a missing tool fails."""
    try:
        mpmath = load_mpmath()
    except ImportError as error:
        print(error)
        return 1
    vars(backend)["wrong"] = False
    plain = {"test": exports["test"]}
    right = {"test": (Reference("test", lambda x: x * x, 1e-12, 0.0), ("x",))}
    wrong = {"test": (Reference("test", lambda x: x * x * 1.001, 1e-12, 0.0), ("x",))}

    def run_with(refs: dict, *, complete: bool) -> Run:
        return reference_run(ReferenceSetup(backend, plain, sources, refs, mpmath), 17, 3,
                             complete=complete)
    good = run_with(right, complete=True)
    assert not good.failures
    assert good.lines[0] == "reference: 1 functions, none: 0, no line: 0, open findings: 0"
    assert run_with({}, complete=True).failures
    assert not run_with({}, complete=False).failures
    with contextlib.redirect_stdout(io.StringIO()) as stream:
        assert run_with(wrong, complete=True).finish() == 1
    for part in ("seed 17 test inputs=", "actual=", "expected=", "difference=", "limit=",
                 "repeat with RICEMATH_RANDOM_SEED=17"):
        assert part in stream.getvalue()

    def absent(_name: str) -> object:
        raise ImportError
    message = ""
    try:
        load_mpmath(absent)
    except ImportError as error:
        message = str(error)
    assert message == MISSING_MPMATH
    return 0


def check_exclusions(root: Path, excluded: dict[str, str]) -> None:
    """Fail if a prototype disappears silently or the maintained list is stale."""
    listed = {row["function"]: row["reason"] for row in
              rows(root / "tools/random_inputs.d/not-drawn.tsv")}
    if listed != excluded:
        message = "not-drawn.tsv differs from the C header; regenerate it with --list-not-drawn"
        raise ValueError(message)


def self_test(*, fault: bool = False) -> int:
    """Prove fresh seeds, replay, retry bounds, form faults and fail-closed cases."""
    header = """
int32_t rm_edl_test(double x, double *out, rm_edl_detail_t *detail);
int32_t rm_edl_test_f32(float x, float *out, rm_edl_detail_t *detail);
int32_t rm_edl_test_ratio(rm_edl_ratio_t x, double *out, rm_edl_detail_t *detail);
int32_t rm_edl_test_i64(int64_t x, double *out, rm_edl_detail_t *detail);
int32_t rm_edl_test_u(const rm_edl_measured_t *inputs,
    rm_edl_uncertain_t *out, rm_edl_detail_t *detail);
int32_t rm_edl_buffer(const double *values, double *out, rm_edl_detail_t *detail);
"""
    exports, excluded = parse_header(header)
    assert set(excluded) == {"buffer"}
    sources = ({("test", "x"): {"low": "1", "high": "4", "kind": "log"}}, {}, {}, set())

    class StandIn:
        """A deliberately controllable implementation at the C boundary."""

        def __init__(self) -> None:
            """Start with a correct function and no rejected cases."""
            self.wrong = False
            self.reject = 0
            self.calls = 0

        def call(self, export: Export, values: list[Value]) -> tuple[int, Value]:
            """Compute a square, optionally corrupting the single precision form."""
            self.calls += 1
            if self.reject:
                self.reject -= 1
                return 10, 0.0
            value = values[0]
            x = nominal(value, export.inputs[0].kind)
            answer = x ** 2
            if export.form == "f32":
                answer = f32(answer) + int(self.wrong)
            if export.form == "u":
                return 0, (answer, abs(answer) / 1000)
            return 0, answer

    backend = StandIn()
    first = exercise(backend, exports, 17, 3, sources)
    second = exercise(backend, exports, 17, 3, sources)
    assert first.table == second.table
    assert first.lines == second.lines
    assert not first.failures
    # Both exact and rounded integer/rational comparisons use their real nominal inputs.
    exact_sources = (sources[0], {}, {"test_ratio": "exact", "test_i64": "exact"}, set())
    assert not exercise(backend, exports, 17, 3, exact_sources).failures
    seed_a, seed_b = secrets.randbits(63), secrets.randbits(63)
    assert seed_a != seed_b
    assert exercise(backend, exports, seed_a, 1, sources).table != exercise(
        backend, exports, seed_b, 1, sources).table
    backend.wrong = True
    bad = exercise(backend, exports, 17, 1, sources)
    with contextlib.redirect_stdout(io.StringIO()) as stream:
        assert bad.finish() == 1
    if fault:
        return bad.finish()
    output = stream.getvalue()
    assert output.startswith("random check: seed 17\n")
    for part in ("test_f32", "inputs=", "actual=", "expected=", "difference=", "limit=",
                 "repeat with RICEMATH_RANDOM_SEED=17"):
        assert part in output
    backend.reject, backend.calls = MAX_ATTEMPTS, 0
    only_plain = {"test": exports["test"]}
    failed = exercise(backend, only_plain, 17, 1, sources)
    assert backend.calls == MAX_ATTEMPTS
    assert failed.failures
    backend.reject = MAX_ATTEMPTS - 1
    retried = exercise(backend, only_plain, 17, 1, sources)
    assert len(retried.table) == 1
    assert not retried.failures
    assert exercise(backend, only_plain, 17, 1, ({}, {}, {}, set())).failures
    # An uncertainty fault must be reported even when its nominal value is correct.
    uncertain = exports["test_u"]
    values = [(2.0, 0.01)]
    good, _, _ = compare_form(backend, uncertain, exports, (values, (4.0, -1.0)), "rounded")
    assert not good
    good, _, _ = compare_form(backend, uncertain, exports, (values, (4.0, math.inf)), "rounded")
    assert not good
    # Explicit native limits admit only the documented relative discrepancy.
    native = exports["test_f32"]
    good, _, _ = compare_form(backend, native, exports, ([2.0], 4.0001), "native")
    assert good
    good, _, _ = compare_form(backend, native, exports, ([2.0], 4.01), "native")
    assert not good
    if self_test_reference(backend, exports, sources):
        return 1
    print("random check self-test: passed")
    return 0


def main() -> int:
    """Run the CLI, keeping the seed on the first line even on setup errors."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count", type=int, default=DEFAULT_COUNT)
    parser.add_argument("--table", type=Path)
    parser.add_argument("--library", type=Path,
                        default=ROOT / "target/debug/libricemath_edl_capi.so")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--self-test-fault", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--list-not-drawn", action="store_true")
    parser.add_argument("--reference", action="store_true",
                        help="compare with the mpmath references of tools/random_reference.d/")
    parser.add_argument("--complete", action="store_true",
                        help="with --reference: a drawn function with no line fails")
    args = parser.parse_args()
    mpmath = None
    if args.reference:
        try:
            mpmath = load_mpmath()
        except ImportError as error:
            print(error)
            return 1
    if args.self_test or args.self_test_fault:
        return self_test(fault=args.self_test_fault)
    seed = int(os.environ["RICEMATH_RANDOM_SEED"]) if "RICEMATH_RANDOM_SEED" in os.environ else (
        secrets.randbits(63))
    if args.count < 1:
        parser.error("--count must be positive")
    try:
        exports, excluded = parse_header((ROOT / "capi/include/ricemath_edl.h").read_text())
        if args.list_not_drawn:
            print("function\treason")
            for name, reason in sorted(excluded.items()):
                print(f"{name}\t{reason}")
            return 0
        check_exclusions(ROOT, excluded)
        backend = Library(args.library)
        findings = {row["function"] for row in rows(ROOT / "tools/random_inputs.d/findings.tsv")}
        if args.reference:
            setup = ReferenceSetup(backend, exports, (*input_sources(ROOT), findings),
                                   load_references(ROOT), mpmath)
            run = reference_run(setup, seed, args.count, complete=args.complete)
            return run.finish()
        run = exercise(backend, exports, seed, args.count, (*input_sources(ROOT), findings))
        if args.table:
            args.table.write_text(f"# seed {seed}\n" + "\n".join(run.table) + "\n")
        return run.finish()
    except (OSError, ValueError, AttributeError, OverflowError, KeyError) as error:
        print(f"random check: seed {seed}")
        print(f"random check: {error}")
        print(f"random check: 1 failures; repeat with RICEMATH_RANDOM_SEED={seed}")
        return 1


if __name__ == "__main__":
    sys.exit(main())
