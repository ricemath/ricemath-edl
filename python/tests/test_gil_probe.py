"""The import of pyrmathedl does not turn the GIL on: run gil_probe.py in a fresh process."""
import json
import os
import subprocess
import sys
import sysconfig
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
PYTHON_DIR = HERE.parent


def same_state(pair: tuple[bool, bool]) -> bool:
    """Return True when the import did not change the GIL state."""
    return pair[0] == pair[1]


def free_threaded_ok(pair: tuple[bool, bool]) -> bool:
    """Return True when a free-threaded Python has no GIL before and after the import."""
    return not pair[0] and not pair[1]


class GilProbe(unittest.TestCase):
    """Tests of the GIL probe."""

    def test_import_keeps_gil_state(self) -> None:
        """A fresh process has the same GIL state before and after the import."""
        env = {**os.environ, "PYTHONPATH": str(PYTHON_DIR)}
        done = subprocess.run(  # noqa: S603
            [sys.executable, str(HERE / "gil_probe.py")],
            capture_output=True, text=True, check=False, env=env,
        )
        assert done.returncode == 0, done.stderr
        got = json.loads(done.stdout.strip().splitlines()[-1])
        assert same_state((got["before"], got["after"])), got
        if sysconfig.get_config_var("Py_GIL_DISABLED"):
            assert free_threaded_ok((got["before"], got["after"])), got

    def test_compare_functions_reject_a_wrong_pair(self) -> None:
        """The compare functions say no to a pair that turned the GIL on."""
        pairs = {"on": (True, True), "off": (False, False), "turned_on": (False, True)}
        assert not same_state(pairs["turned_on"])
        assert not free_threaded_ok(pairs["turned_on"])
        assert not free_threaded_ok(pairs["on"])
        assert same_state(pairs["on"])
        assert free_threaded_ok(pairs["off"])


if __name__ == "__main__":
    unittest.main()
