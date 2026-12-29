"""Errors. Each class is also a `ValueError` and has the fields kind, line, key and reason."""
from __future__ import annotations

# status -> kind name (the values of capi/include/ricemath_edl.h)
_STATUS = {
    1: "NullPointer", 2: "Internal", 3: "BadArgument", 4: "LengthMismatch", 10: "OutOfRange",
    11: "NotFinite", 12: "BadSetting", 20: "BadStdDev", 21: "BadCorrelation", 22: "Unavailable",
    30: "UnknownKey", 31: "UnknownSet", 32: "BadNumber", 33: "OutOfRange",
    34: "NegativeStdDev", 35: "BadSyntax", 36: "TooDeep", 37: "DuplicateKey",
    38: "DuplicateSection", 39: "NotSupported",
}


class EdlError(ValueError):
    """Base class of the errors of pyrmathedl."""

    def __init__(self, kind: str, line: int = 0, key: str = "", reason: str = "",
                 file: str | None = None) -> None:
        self.kind = kind
        self.line = line
        self.key = key
        self.reason = reason
        self.file = file
        self.index: int | None = None  # the row of a batch call that failed
        super().__init__(self._text())

    def _text(self) -> str:
        where = ""
        if self.file:
            where = f"{self.file}:{self.line}: " if self.line else f"{self.file}: "
        elif self.line:
            where = f"line {self.line}: "
        key = f" (key {self.key})" if self.key else ""
        return f"{where}{self.kind}: {self.reason}{key}"

    def __reduce__(self) -> tuple[type[EdlError], tuple[object, ...]]:
        return (type(self), (self.kind, self.line, self.key, self.reason, self.file))


class ConfigError(EdlError):
    """Wrong config text: a file, a `.env` text or an environment variable."""


class SettingError(EdlError):
    """A wrong key or value of a call such as `set`."""


def kind_of(status: int) -> str:
    return _STATUS.get(status, f"Status{status}")


def make(status: int, line: int, key: str, reason: str, file: str | None = None) -> EdlError:
    cls = ConfigError if status >= 30 else SettingError
    return cls(kind_of(status), line, key, reason, file)
