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


def same_state(before: bool, after: bool) -> bool:
    """Return True when the import did not change the GIL state."""
    return before == after


def free_threaded_ok(before: bool, after: bool) -> bool:
    """Return True when a free-threaded Python has no GIL before and after the import."""
    return not before and not after


class GilProbe(unittest.TestCase):
    def test_import_keeps_gil_state(self) -> None:
        env = {**os.environ, "PYTHONPATH": str(PYTHON_DIR)}
        done = subprocess.run(
            [sys.executable, str(HERE / "gil_probe.py")],
            capture_output=True, text=True, check=False, env=env,
        )
        self.assertEqual(done.returncode, 0, done.stderr)
        got = json.loads(done.stdout.strip().splitlines()[-1])
        self.assertTrue(same_state(got["before"], got["after"]), got)
        if sysconfig.get_config_var("Py_GIL_DISABLED"):
            self.assertTrue(free_threaded_ok(got["before"], got["after"]), got)

    def test_compare_functions_reject_a_wrong_pair(self) -> None:
        self.assertFalse(same_state(False, True))
        self.assertFalse(free_threaded_ok(False, True))
        self.assertFalse(free_threaded_ok(True, True))
        self.assertTrue(same_state(True, True))
        self.assertTrue(free_threaded_ok(False, False))


if __name__ == "__main__":
    unittest.main()
