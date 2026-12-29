"""Array calls: `<name>_batch` takes sequences or buffers of numbers and gives `array.array('d')`.

No physics is in this file. A buffer object (a NumPy array, `memoryview`, `array.array`) is read
through the buffer protocol; NumPy is not a dependency.
"""
from __future__ import annotations

import ctypes as C
from array import array
from collections.abc import Sequence
from itertools import starmap
from typing import Any

from . import _native as N
from .core import Settings, _bytes, _raise, _resolve
from .errors import EdlError

_READY: set[str] = set()


def to_array(name: str, values: Any) -> array[float]:
    """A new `array.array('d')` with the numbers of a list, tuple, array or buffer object."""
    if isinstance(values, (list, tuple)):
        return array("d", values)
    try:
        view = memoryview(values)
    except TypeError:
        return array("d", values)  # any other iterable of numbers
    if view.ndim != 1:
        raise EdlError("BadArgument", 0, name, "the buffer must have one dimension")
    if view.format == "d" and view.c_contiguous:
        out = array("d")
        out.frombytes(view.cast("B"))
        return out
    return array("d", view.tolist())


def call_batch(sym: str, names: Sequence[str], columns: Sequence[Any], settings: Settings | None,
               key: str | None, uses_settings: bool, uses_key: bool) -> array[float]:
    """One batch call: every column has the same length; the result has that length."""
    arrays = list(starmap(to_array, zip(names, columns, strict=True)))
    length = len(arrays[0])
    for n, a in zip(names, arrays, strict=True):
        if len(a) != length:
            raise EdlError("LengthMismatch", 0, n, f"{n} has {len(a)} numbers, expected {length}")
    if uses_key and not key:
        raise EdlError("UnknownSet", 0, "calibration", "a calibration key is required")
    if length == 0:
        return array("d")
    fn = getattr(N.lib, sym)
    if sym not in _READY:
        types: list = [C.c_void_p, C.c_size_t] if uses_key else []
        types += [C.c_void_p] if uses_settings else []
        types += [C.c_void_p] * len(names)
        types += [C.c_size_t, C.c_void_p, C.c_size_t, C.POINTER(C.c_size_t), C.POINTER(N.Detail)]
        fn.restype, fn.argtypes = C.c_int32, types  # noqa
        _READY.add(sym)
    out = array("d", bytes(8 * length))
    args: list = []
    if uses_settings:
        args.append(_resolve(settings)._ptr)
    if uses_key:
        kb = _bytes(key or "")
        args += [kb, len(kb)]
    args += [a.buffer_info()[0] for a in arrays]
    bad, det = C.c_size_t(0), N.Detail()
    args += [length, out.buffer_info()[0], length, C.byref(bad), C.byref(det)]
    st = fn(*args)
    if st:
        try:
            _raise(st, det)
        except EdlError as error:
            error.index = bad.value  # the place of the first bad row
            error.args = (f"{error} (row {bad.value})",)
            raise
    return out
