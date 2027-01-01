"""ricemath-edl for Python: settings from ricemath.yml, .env and the environment."""

from __future__ import annotations

import os as _os

from . import functions as _functions
from ._call import (
    DeploymentLimits,
    LandingEllipse,
    LimitCheck,
    Uncertain,
    Warning_,
    WindDrift,
)
from .core import Measured, Settings, _initial, load_env_file
from .errors import ConfigError, EdlError, SettingError
from .functions import *

__version__ = "0.1.0"

# The object of the package. Order: defaults, file (RICEMATH_CONFIG), environment, values that the
# program sets on this object, the argument `settings=` of one call. No folder is searched.
settings: Settings = _initial(_os.environ)

__all__ = [
    "ConfigError",
    "DeploymentLimits",
    "EdlError",
    "LandingEllipse",
    "LimitCheck",
    "Measured",
    "SettingError",
    "Settings",
    "Uncertain",
    "Warning_",
    "WindDrift",
    "__version__",
    "load_env_file",
    "settings",
]
__all__ += _functions.__all__
