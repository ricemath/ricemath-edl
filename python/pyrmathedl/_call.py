"""Runtime of the generated functions: plain, uncertain and correlated calls of the C library.

The table of each function (symbols and argument kinds) is written by tools/gen_python.py from
capi/include/ricemath_edl.h. No physics and no number of a paper is in this file.
"""
from __future__ import annotations

import ctypes as C
from collections.abc import Sequence
from typing import Any, NamedTuple, Self

from . import _native as N
from .core import Measured, Settings, _bytes, _raise, _resolve, _text
from .errors import EdlError

_KIND_NAMES = {1: "NearLimit", 2: "OutsideCalibration"}


class Warning_(NamedTuple):
    """A warning of an uncertain result: its kind and the name of the input."""

    kind: str
    input: str


class Uncertain(Measured):
    """An uncertain number: `value`, `std_dev` and `warning` (None or a `Warning_`)."""

    warning: Warning_ | None

    def __new__(cls, value: float, std_dev: float = 0.0,
                warning: Warning_ | None = None) -> Self:
        obj = super().__new__(cls, value, std_dev)
        obj.warning = warning
        return obj

    @property
    def value(self) -> float:
        return float(self)

    def __repr__(self) -> str:
        return f"Uncertain({float(self)!r}, {self.std_dev!r}, {self.warning!r})"


class _Out(C.Structure):
    _fields_ = [("value", C.c_double), ("std_dev", C.c_double), ("warning_kind", C.c_int32),
                ("warning_input", C.c_void_p), ("warning_input_len", C.c_size_t)]


_CTYPES = {"S": C.c_void_p, "D": C.c_double, "O": C.POINTER(C.c_double),
           "I": C.c_void_p, "V": C.c_void_p, "E": C.c_void_p, "R": C.c_void_p,
           "U": C.c_void_p, "G": C.c_void_p, "T": C.POINTER(N.Detail)}
_READY: set[str] = set()


def _symbol(name: str, kinds: str):
    fn = getattr(N.lib, name)
    if name not in _READY:
        types: list = []
        for k in kinds:
            types += [C.c_void_p, C.c_size_t] if k == "K" else [_CTYPES[k]]
        fn.restype = C.c_int32
        fn.argtypes = types
        _READY.add(name)
    return fn


def _is_uncertain(x: object) -> bool:
    return hasattr(x, "std_dev")


def _flat_matrix(correlation: Sequence[Sequence[float]], n: int) -> list[float]:
    rows = [list(r) for r in correlation]
    if len(rows) != n or any(len(r) != n for r in rows):
        raise EdlError("BadCorrelation", 0, "correlation", f"the matrix must be {n} by {n}")
    return [v for row in rows for v in row]


def _result(out: _Out) -> Uncertain:
    warning = None
    if out.warning_kind:
        warning = Warning_(_KIND_NAMES.get(out.warning_kind, str(out.warning_kind)),
                           _text(out.warning_input, out.warning_input_len))
    return Uncertain(out.value, out.std_dev, warning)


def _build(kinds: str, settings: Settings | None, key: str | None, **named) -> list:
    args: list = []
    for k in kinds:
        if k == "S":
            args.append(_resolve(settings)._ptr)
        elif k == "K":
            kb = _bytes(key or "")
            args += [kb, len(kb)]
        else:
            args.append(named[k])
    return args


def _plain_args(kinds: str, settings: Settings | None, calibration: str | None,
                vals: list[float], outs: list[C.c_double], det: N.Detail) -> list:
    it, oit = iter(vals), iter(outs)
    args: list = []
    for k in kinds:
        if k == "S":
            args.append(_resolve(settings)._ptr)
        elif k == "K":
            kb = _bytes(calibration or "")
            args += [kb, len(kb)]
        elif k == "D":
            args.append(next(it))
        elif k == "O":
            args.append(C.byref(next(oit)))
        else:
            args.append(C.byref(det))
    return args


def _plain_call(spec: dict, args: tuple, settings: Settings | None, calibration: str | None,
                det: N.Detail) -> Any:
    nout = spec["nout"]
    for sym, kinds in spec["plain"]:
        if ("K" in kinds) == (calibration is not None):
            outs = [C.c_double(0) for _ in range(nout)]
            call_args = _plain_args(kinds, settings, calibration,
                                    [float(a) for a in args], outs, det)
            st = _symbol(sym, kinds)(*call_args)
            if st:
                _raise(st, det)
            return outs[0].value if nout == 1 else complex(outs[0].value, outs[1].value)
    return None


def _uncertain_call(spec: dict, args: tuple, settings: Settings | None, key: str | None,
                    correlation: Sequence[Sequence[float]] | None, det: N.Detail) -> list[Uncertain]:
    nin, nout = spec["nin"], spec["nout"]
    values = (C.c_double * nin)(*[float(a) for a in args])
    sds = (C.c_double * nin)(*[float(getattr(a, "std_dev", 0.0)) for a in args])
    outs = (_Out * nout)()
    if correlation is not None:
        flat = _flat_matrix(correlation, nin)
        corr = (C.c_double * len(flat))(*flat)
        grad = (C.c_double * (nin * nout))()
        sym, kinds = spec["p"]
        call_args = _build(kinds, settings, key, V=values, E=sds, R=corr, U=outs, G=grad,
                           T=C.byref(det))
    else:
        meas = (N.Measured * nin)()
        for i in range(nin):
            meas[i].value, meas[i].std_dev = values[i], sds[i]
        sym, kinds = spec["u"]
        call_args = _build(kinds, settings, key, I=meas, U=outs, T=C.byref(det))
    call_args = [C.cast(a, C.c_void_p) if isinstance(a, (C.Array, C.Structure)) else a
                 for a in call_args]
    st = _symbol(sym, kinds)(*call_args)
    if st:
        _raise(st, det)
    return [_result(o) for o in outs]


def call(spec: dict, args: tuple, settings: Settings | None, calibration: str | None,
         correlation: Sequence[Sequence[float]] | None) -> Any:
    """One call. `spec` has name, nin, nout, plain (list of (symbol, kinds)), u, p, default_key."""
    nin, nout = spec["nin"], spec["nout"]
    if len(args) != nin:
        raise TypeError(f"{spec['name']}() takes {nin} arguments, {len(args)} given")
    uncertain = correlation is not None or any(_is_uncertain(a) for a in args)
    det = N.Detail()
    if not uncertain:
        plain = _plain_call(spec, args, settings, calibration, det)
        if plain is not None:
            return plain
    key = calibration if calibration is not None else spec["default_key"]
    if key is None and any("K" in k for _, k in (spec["u"], spec["p"])):
        raise EdlError("UnknownSet", 0, "calibration", "a calibration key is required")
    results = _uncertain_call(spec, args, settings, key, correlation, det)
    if not uncertain:
        return results[0].value if nout == 1 else complex(results[0].value, results[1].value)
    return results[0] if nout == 1 else tuple(results)
