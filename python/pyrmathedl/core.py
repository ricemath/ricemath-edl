"""The class `Settings`: a block of the C library with a file, environment and call interface."""
from __future__ import annotations

import ctypes as C
import os
import re
from collections.abc import Mapping
from fractions import Fraction
from os import PathLike
from pathlib import Path
from typing import Any, ClassVar, Literal, Self, cast, overload

from . import _native as N
from .errors import EdlError, SettingError, make

_ENV_PREFIX = "RICEMATH_EDL_"
_YAML_LINE = re.compile(r"^(\s*)([A-Za-z0-9_.]+):(.*)$")


class Measured(float):
    """A value with its standard deviation (`std_dev`, 0.0 when none)."""

    std_dev: float

    def __new__(cls, value: float, std_dev: float = 0.0) -> Self:
        obj = super().__new__(cls, value)
        obj.std_dev = std_dev
        return obj

    def __repr__(self) -> str:
        return f"Measured({float(self)!r}, {self.std_dev!r})"


def _text(ptr: int | None, length: int) -> str:
    return C.string_at(ptr, length).decode("utf-8", "replace") if ptr and length else ""


def _bytes(s: str) -> bytes:
    return s.encode("utf-8")


def _raise(status: int, detail: N.Detail, text: bytes | None = None, key: str = "",
           file: str | None = None) -> None:
    arg = _text(detail.argument, detail.argument_len) or key
    if text is not None and detail.line and detail.end > detail.start and detail.end <= len(text):
        arg = text[detail.start:detail.end].decode("utf-8", "replace")
    raise make(status, detail.line, arg, _text(detail.reason, detail.reason_len), file)


_INFO: dict[str, str] | None = None  # attribute name -> key
_SETS: set[str] = set()


def _keys() -> dict[str, str]:
    global _INFO
    if _INFO is None:
        table: dict[str, str] = {}
        info = N.SettingInfo()
        det = N.Detail()
        for i in range(N.lib.rm_edl_settings_info_count()):
            if N.lib.rm_edl_settings_info(i, C.byref(info), C.byref(det)) == 0:
                key = _text(info.key, info.key_len)
                table[key.replace(".", "_")] = key
        _INFO = table
    return _INFO


def _key_of(name: str) -> str | None:
    """Key of an attribute name: `speed` of a number, or `set_field` + `_` + a name in the set."""
    table = _keys()
    key = table.get(name)
    if key is not None:
        return key
    for field, real in table.items():
        if name.startswith(field + "_") and real in _set_fields():
            return real + "." + name[len(field) + 1:]
    return None


def _set_fields() -> set[str]:
    """Keys that choose a set (they have no number of their own)."""
    if not _SETS:
        probe = Settings()
        for key in _keys().values():
            try:
                probe.get(key)
            except EdlError:
                _SETS.add(key)
    return _SETS


def _describe_rows(settings: Settings) -> dict[str, dict[str, Any]]:
    """The table of `describe`: one row per number and one per member of a set."""
    rows: dict[str, dict[str, Any]] = {}
    info, det = N.SettingInfo(), N.Detail()
    origin = settings._origin
    members = [re.match(r"\s+([a-z0-9_]+):", line) for line in settings.yaml().splitlines()]
    members = [m.group(1) for m in members if m and not m.group(1).endswith("_sd")]
    for i in range(N.lib.rm_edl_settings_info_count()):
        if N.lib.rm_edl_settings_info(i, C.byref(info), C.byref(det)):
            continue
        key = _text(info.key, info.key_len)
        unit, cite = _text(info.unit, info.unit_len), _text(info.citation, info.citation_len)
        locator = _text(info.locator, info.locator_len)
        citation = cite if locator in ("", "-") else f"{cite}; locator: {locator}"
        try:
            got = settings.get(key)
        except EdlError:  # a set: show its members
            name = next(m.group(1) for m in (re.search(r"set: (\S+)", settings.yaml()),) if m)
            rows[key] = {"value": None, "std_dev": None, "unit": unit, "citation": citation,
                         "origin": origin.get(key, "default"), "set": name}
            for member in members:
                sub = f"{key}.{member}"
                if member == "set":
                    continue
                try:
                    m = settings.get(sub)
                except EdlError:
                    continue
                rows[sub] = {"value": float(m), "std_dev": m.std_dev, "unit": unit,
                             "citation": f"{citation} (set {name})",
                             "origin": origin.get(sub, origin.get(key, "default"))}
            continue
        rows[key] = {"value": float(got), "std_dev": got.std_dev, "unit": unit,
                     "citation": citation, "origin": origin.get(key, "default")}
    return rows


class Settings:
    """The settings of the library. Each key is an attribute (dots of a key are `_`).

    A number reads as `Measured` (a float with `std_dev`). Set a number with a float, a
    `(value, std_dev)` pair, a `Measured` or a `Fraction` (exact); set a set field with its key text.
    """

    _ptr: int
    _origin: dict[str, str]

    def __init__(self) -> None:
        size, align = N.lib.rm_edl_settings_size(), N.lib.rm_edl_settings_align()
        raw = C.create_string_buffer(size + align)
        offset = (-C.addressof(raw)) % align
        object.__setattr__(self, "_raw", raw)
        object.__setattr__(self, "_ptr", C.addressof(raw) + offset)
        object.__setattr__(self, "_origin", {})  # key -> where the value came from
        det = N.Detail()
        st = N.lib.rm_edl_settings_default(self._ptr, C.byref(det))
        if st:
            _raise(st, det)

    # --- construction -------------------------------------------------------------------
    @classmethod
    def from_file(cls, path: str | PathLike[str]) -> Settings:
        return cls().apply_file(path)

    @classmethod
    def from_env(cls, environ: Mapping[str, str] | None = None) -> Settings:
        return cls().apply_env(environ)

    def copy(self) -> Settings:
        other = Settings()
        C.memmove(other._ptr, self._ptr, N.lib.rm_edl_settings_size())
        other._origin.update(self._origin)
        return other

    # --- sources (each changes this object) ---------------------------------------------
    def apply_yaml(self, text: str | bytes, file: str | None = None) -> int:
        data = text if isinstance(text, bytes) else _bytes(text)
        count = self._apply(N.lib.rm_edl_settings_apply_yaml, data, file)
        self._note_yaml(data.decode("utf-8", "replace"), file)
        return count

    def apply_env_text(self, text: str | bytes, file: str | None = None) -> int:
        data = text if isinstance(text, bytes) else _bytes(text)
        count = self._apply(N.lib.rm_edl_settings_apply_env_text, data, file)
        for number, line in enumerate(data.decode("utf-8", "replace").splitlines(), 1):
            name, _, _ = line.strip().removeprefix("export ").partition("=")
            self._note_env(name.strip(), f"{file or 'env text'}:{number}")
        return count

    def apply_file(self, path: str | PathLike[str]) -> Settings:
        self.apply_yaml(Path(path).read_bytes(), os.fspath(path))
        return self

    def apply_env(self, environ: Mapping[str, str] | None = None) -> Settings:
        env = os.environ if environ is None else environ
        for name in sorted(env):
            nb, vb = _bytes(name), _bytes(env[name])
            applied, det = C.c_int32(0), N.Detail()
            st = N.lib.rm_edl_settings_apply_env_var(self._ptr, nb, len(nb), vb, len(vb),
                                                     C.byref(applied), C.byref(det))
            if st:
                _raise(st, det, key=name)
            if applied.value:
                self._note_env(name, f"environment variable {name}")
        return self

    # --- where a value came from ----------------------------------------------------------
    def _note(self, key: str, origin: str) -> None:
        key = key.removesuffix("_sd")
        stale = [k for k in self._origin if k.startswith(key + ".")] if key in _set_fields() else []
        for k in stale:
            del self._origin[k]
        self._origin[key] = origin

    def _note_env(self, name: str, origin: str) -> None:
        if name.startswith(_ENV_PREFIX):
            self._note(name[len(_ENV_PREFIX):].lower().replace("__", "."), origin)

    def _note_yaml(self, text: str, file: str | None) -> None:
        path: list[tuple[int, str]] = []
        inside = False
        for number, raw in enumerate(text.splitlines(), 1):
            m = _YAML_LINE.match(raw.split("#", 1)[0].rstrip())
            if not m:
                continue
            indent, name = len(m.group(1)), m.group(2)
            while path and path[-1][0] >= indent:
                path.pop()
            if indent == 0:
                inside = name == "edl"
            elif inside:
                prefix = [n for _, n in path if n != "edl"]
                key = ".".join([*prefix, name])
                if m.group(3).strip():
                    if name != "set":
                        self._note(key, f"file {file or 'yaml text'}:{number}")
                    else:
                        self._note(".".join(prefix), f"file {file or 'yaml text'}:{number}")
            path.append((indent, name))

    def _apply(self, fn, data: bytes, file: str | None) -> int:
        applied, det = C.c_size_t(0), N.Detail()
        st = fn(self._ptr, data, len(data), C.byref(applied), C.byref(det))
        if st:
            _raise(st, det, data, file=file)
        return applied.value

    # --- one key ------------------------------------------------------------------------
    def get(self, key: str) -> Measured:
        kb, out, det = _bytes(key), N.Measured(), N.Detail()
        st = N.lib.rm_edl_settings_get(self._ptr, kb, len(kb), C.byref(out), C.byref(det))
        if st:
            _raise(st, det, key=key)
        return Measured(out.value, out.std_dev)

    def set(self, key: str, value: object) -> None:
        kb, det = _bytes(key), N.Detail()
        if isinstance(value, str):
            vb = _bytes(value)
            st = N.lib.rm_edl_settings_set_named(self._ptr, kb, len(kb), vb, len(vb), C.byref(det))
        elif isinstance(value, Fraction):
            lim = 1 << 63
            if not (-lim <= value.numerator < lim and 0 < value.denominator < lim):
                raise SettingError("OutOfRange", 0, key, "fraction does not fit in 64 bits")
            st = N.lib.rm_edl_settings_set_fraction(self._ptr, kb, len(kb), value.numerator,
                                                    value.denominator, C.byref(det))
        else:
            sd = 0.0
            if isinstance(value, Measured):
                sd = value.std_dev
            elif isinstance(value, tuple):
                value, sd = value
            st = N.lib.rm_edl_settings_set(self._ptr, kb, len(kb), cast(float, value), float(sd),
                                           C.byref(det))
        if st:
            _raise(st, det, key=key)
        self._note(key, "program")

    def __getattr__(self, name: str) -> Measured:
        key = None if name.startswith("_") else _key_of(name)
        if key is None:
            raise AttributeError(name)
        try:
            return self.get(key)
        except EdlError as error:
            if error.kind == "UnknownKey":  # a set field has no number
                raise AttributeError(name) from None
            raise

    def __setattr__(self, name: str, value: object) -> None:
        key = _key_of(name)
        if key is None:
            raise AttributeError(f"Settings has no key {name!r}")
        self.set(key, value)

    def __dir__(self) -> list[str]:
        return sorted(set(super().__dir__()) | set(_keys()))

    # --- output -------------------------------------------------------------------------
    def yaml(self) -> str:
        det, needed = N.Detail(), C.c_size_t(0)
        st = N.lib.rm_edl_settings_yaml(self._ptr, None, 0, C.byref(needed), C.byref(det))
        if st:
            _raise(st, det)
        buf = C.create_string_buffer(needed.value + 1)
        st = N.lib.rm_edl_settings_yaml(self._ptr, buf, needed.value, C.byref(needed), C.byref(det))
        if st:
            _raise(st, det)
        return buf.raw[: needed.value].decode("utf-8")

    @overload
    def describe(self, as_dict: Literal[True]) -> dict[str, dict[str, Any]]: ...
    @overload
    def describe(self, as_dict: Literal[False] = False) -> str: ...
    def describe(self, as_dict: bool = False) -> str | dict[str, dict[str, Any]]:
        """Each key with value, standard deviation, unit, citation and origin.

        The origin is `default`, `file <path>:<line>`, `environment variable <name>` (or
        `<path>:<line>` of a `.env` file) or `program`. Text by default; a dictionary with
        `as_dict=True`.
        """
        rows = _describe_rows(self)
        if as_dict:
            return rows
        lines = []
        for key, row in rows.items():
            sd = row["std_dev"]
            value = row["value"] if row["value"] is not None else f"set {row['set']}"
            tail = f" +- {sd!r}" if sd else ""
            lines.extend((f"{key} = {value!r}{tail}  [{row['unit']}]  from {row['origin']}",
                          f"    citation: {row['citation']}"))
        return "\n".join(lines)

    def fingerprint(self) -> int:
        out, det = C.c_uint64(0), N.Detail()
        st = N.lib.rm_edl_settings_fingerprint(self._ptr, C.byref(out), C.byref(det))
        if st:
            _raise(st, det)
        return out.value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Settings) and self.yaml() == other.yaml()

    __hash__: ClassVar[None]  # type: ignore[assignment]  # unhashable: equal settings are mutable

    def __repr__(self) -> str:
        return f"Settings(fingerprint={self.fingerprint():#018x})"


def load_env_file(path: str | PathLike[str]) -> Settings:
    """Read a `.env` file into a new `Settings`. `os.environ` does not change."""
    data = Path(path).read_bytes()
    result = Settings()
    result.apply_env_text(data, os.fspath(path))
    return result


def _initial(environ: Mapping[str, str]) -> Settings:
    """Defaults, then the file that RICEMATH_CONFIG names, then RICEMATH_EDL_* variables."""
    result = Settings()
    path = environ.get("RICEMATH_CONFIG")
    if path:
        result.apply_file(path)
    result.apply_env(environ)
    return result


def _resolve(settings: Settings | None) -> Settings:
    from . import (
        settings as module_settings,  # the object of the package, set at import
    )
    return module_settings if settings is None else settings
