"""Wheel contract: build the wheel from a copy of python/, check it, install it in an empty folder.

Each step that needs a tool that is missing does not run and prints the reason. No network.
"""
import importlib.resources
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LIB_NAMES = ("libricemath_edl_capi.so", "libricemath_edl_capi.dylib", "ricemath_edl_capi.dll")


def find_library() -> Path | None:
    override = os.environ.get("PYRMATHEDL_LIB")
    found = [Path(override)] if override else []
    found += [ROOT / "target" / p / n for p in ("release", "debug") for n in LIB_NAMES]
    return next((p for p in found if p.is_file()), None)


def missing_tool() -> str | None:
    for module in ("setuptools", "wheel", "pip"):
        try:
            __import__(module)
        except ImportError:
            return f"build tool missing: python module {module}"
    return None


class WheelContract(unittest.TestCase):  # noqa
    def test_assistant_resource(self):
        try:
            import pyrmathedl  # noqa: F401
        except ModuleNotFoundError:
            sys.path.insert(0, str(ROOT / "python"))
        resource = importlib.resources.files("pyrmathedl").joinpath("assistant.json")
        raw = resource.read_bytes()
        self.assertEqual(raw, (ROOT / "docs/assistant/functions.json").read_bytes())
        data = json.loads(raw.decode("utf-8"))
        self.assertEqual(data["library"], "ricemath-edl")
        self.assertGreaterEqual(len(data["functions"]), 31)

    def test_wheel(self):
        library = find_library()
        if library is None:
            self.skipTest("no built C library (cargo build -p ricemath-edl-capi)")
        reason = missing_tool()
        if reason:
            self.skipTest(reason)
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            source = work / "python"
            shutil.copytree(ROOT / "python", source, ignore=shutil.ignore_patterns(
                "__pycache__", "_lib", "build", "dist", "*.egg-info", "*.whl"))
            for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
                shutil.copy2(ROOT / name, source / name)
            (source / "pyrmathedl" / "_lib").mkdir()
            shutil.copy2(library, source / "pyrmathedl" / "_lib" / library.name)
            dist = work / "dist"
            env = {k: v for k, v in os.environ.items() if k != "PYRMATHEDL_LIB"}
            env["PIP_NO_INDEX"] = "1"
            build = subprocess.run(
                [sys.executable, "-m", "pip", "wheel", "--no-deps", "--no-build-isolation",
                 "--no-index", "-w", str(dist), str(source)],
                capture_output=True, text=True, env=env, cwd=work, check=False)
            self.assertEqual(build.returncode, 0, build.stdout + build.stderr)
            wheels = list(dist.glob("pyrmathedl-*.whl"))
            self.assertEqual(len(wheels), 1, wheels)
            self.assertNotIn("-none-any", wheels[0].name)  # it holds a binary library
            with zipfile.ZipFile(wheels[0]) as z:
                libs = [n for n in z.namelist() if Path(n).name in LIB_NAMES]
                self.assertEqual(libs, [f"pyrmathedl/_lib/{library.name}"])
                self.assertIn("pyrmathedl/assistant.json", z.namelist())
                want_assistant = (ROOT / "docs/assistant/functions.json").read_bytes()
                self.assertEqual(z.read("pyrmathedl/assistant.json"), want_assistant)
                for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
                    members = [n for n in z.namelist() if n.endswith(".dist-info/licenses/" + name)]
                    self.assertEqual(len(members), 1, (name, z.namelist()))
                    self.assertEqual(z.read(members[0]), (ROOT / name).read_bytes(), name)
                empty = work / "site"
                empty.mkdir()
                z.extractall(empty)
            run = subprocess.run(
                [sys.executable, "-I", "-c",
                 ("import importlib.resources, sys; sys.path.insert(0, sys.argv[1]);"
                  "import pyrmathedl as p;"
                  "raw = importlib.resources.files('pyrmathedl').joinpath('assistant.json').read_bytes();"
                  "print(p.__file__); print(repr(p.canopy_diameter(10.0, 1.5))); print(raw.hex())"),
                 str(empty)],
                capture_output=True, text=True, env=env, cwd=work, check=False)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            lines = run.stdout.splitlines()
            self.assertTrue(lines[0].startswith(str(empty)), lines[0])
            self.assertEqual(float(lines[1]), 2.9134624815788777)
            self.assertEqual(bytes.fromhex(lines[2]), want_assistant)


if __name__ == "__main__":
    unittest.main()
