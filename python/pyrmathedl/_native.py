"""Loader and ctypes declarations of the C library. No settings logic here."""
from __future__ import annotations

import ctypes as C
import os
import sys
from pathlib import Path

_NAMES = {"win32": "ricemath_edl_capi.dll", "darwin": "libricemath_edl_capi.dylib"}
_NAME = _NAMES.get(sys.platform, "libricemath_edl_capi.so")


def _candidates() -> list[Path]:
    here = Path(__file__).resolve().parent
    found = []
    override = os.environ.get("PYRMATHEDL_LIB")
    if override:
        found.append(Path(override))
    found.append(here / "_lib" / _NAME)
    root = here.parent.parent
    for profile in ("release", "debug"):
        found.append(root / "target" / profile / _NAME)
    return found


def _load() -> C.CDLL:
    tried = _candidates()
    for path in tried:
        if path.is_file():
            return C.CDLL(str(path))
    raise ImportError("pyrmathedl: C library not found; looked in: " + ", ".join(map(str, tried)))


class Detail(C.Structure):
    _fields_ = [("kind", C.c_int32), ("argument", C.c_void_p), ("argument_len", C.c_size_t),
                ("reason", C.c_void_p), ("reason_len", C.c_size_t), ("line", C.c_uint32),
                ("start", C.c_uint32), ("end", C.c_uint32)]


class Measured(C.Structure):
    _fields_ = [("value", C.c_double), ("std_dev", C.c_double)]


class SettingInfo(C.Structure):
    _fields_ = [("key", C.c_void_p), ("key_len", C.c_size_t), ("unit", C.c_void_p),
                ("unit_len", C.c_size_t), ("citation", C.c_void_p), ("citation_len", C.c_size_t),
                ("locator", C.c_void_p), ("locator_len", C.c_size_t), ("text", C.c_void_p),
                ("text_len", C.c_size_t), ("exact", C.c_int32)]


lib = _load()
_P = C.c_void_p
_S = C.c_size_t
_D = C.POINTER(Detail)


def _decl(name: str, restype, *argtypes) -> None:
    fn = getattr(lib, name)
    fn.restype = restype
    fn.argtypes = list(argtypes)


_decl("rm_edl_settings_size", _S)
_decl("rm_edl_settings_align", _S)
_decl("rm_edl_settings_default", C.c_int32, _P, _D)
_decl("rm_edl_settings_get", C.c_int32, _P, _P, _S, C.POINTER(Measured), _D)
_decl("rm_edl_settings_set", C.c_int32, _P, _P, _S, C.c_double, C.c_double, _D)
_decl("rm_edl_settings_set_fraction", C.c_int32, _P, _P, _S, C.c_int64, C.c_int64, _D)
_decl("rm_edl_settings_set_named", C.c_int32, _P, _P, _S, _P, _S, _D)
_decl("rm_edl_settings_apply_yaml", C.c_int32, _P, _P, _S, C.POINTER(C.c_size_t), _D)
_decl("rm_edl_settings_apply_env_text", C.c_int32, _P, _P, _S, C.POINTER(C.c_size_t), _D)
_decl("rm_edl_settings_apply_env_var", C.c_int32, _P, _P, _S, _P, _S, C.POINTER(C.c_int32), _D)
_decl("rm_edl_settings_yaml", C.c_int32, _P, _P, _S, C.POINTER(C.c_size_t), _D)
_decl("rm_edl_settings_fingerprint", C.c_int32, _P, C.POINTER(C.c_uint64), _D)
_decl("rm_edl_settings_validate", C.c_int32, _P, _D)
_decl("rm_edl_settings_info_count", _S)
_decl("rm_edl_settings_info", C.c_int32, _S, C.POINTER(SettingInfo), _D)
_decl("rm_edl_heating_radiative_equilibrium_temperature_with", C.c_int32, _P, C.c_double,
      C.c_double, C.POINTER(C.c_double), _D)
_decl("rm_edl_plasma_plasma_frequency_with", C.c_int32, _P, C.c_double,
      C.POINTER(C.c_double), _D)
