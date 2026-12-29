"""Tests of pyrmathedl: the cases of spec/config_cases.tsv, the order of sources, errors, threads."""
import os
import subprocess
import sys
import tempfile
import threading
import unittest
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathedl as P


def unescape(s):
    return s.replace("\\n", "\n").replace("\\r", "\r").replace("\\t", "\t")


def cases():
    for line in (ROOT / "spec" / "config_cases.tsv").read_text().splitlines():
        if line and not line.startswith("#"):
            cols = line.split("\t")
            yield cols[0], cols[1], unescape(cols[2]), cols[3], (cols[4] if len(cols) > 4 else "")


class ConfigCases(unittest.TestCase):
    def test_every_case(self):
        count = 0
        for cid, form, text, expect, checks in cases():
            with self.subTest(cid):
                s = P.Settings()
                before = s.yaml()
                words = expect.split(" ")
                apply = s.apply_yaml if form == "yaml" else s.apply_env_text
                if words[0] == "ok":
                    self.assertEqual(apply(text), int(words[1]))
                else:
                    with self.assertRaises(P.ConfigError) as ctx:
                        apply(text)
                    self.assertEqual(ctx.exception.kind, words[1])
                    self.assertEqual(ctx.exception.line, int(words[2]))
                    self.assertIsInstance(ctx.exception, ValueError)
                    self.assertEqual(s.yaml(), before)
                for check in filter(None, checks.split(";")):
                    key, rest = check.split("=")
                    value, sd = rest.split(" ")
                    got = s.get(key)
                    self.assertEqual((float(got), got.std_dev), (float(value), float(sd)))
            count += 1
        self.assertGreater(count, 40)


class Basics(unittest.TestCase):
    def test_defaults_copy_fingerprint_yaml(self):
        a = P.Settings()
        b = a.copy()
        self.assertEqual(a.fingerprint(), b.fingerprint())
        b.constants_speed_of_light = 3e8
        self.assertNotEqual(a.fingerprint(), b.fingerprint())
        self.assertEqual(a.constants_speed_of_light, 299792458.0)
        c = P.Settings()
        c.apply_yaml(b.yaml())
        self.assertEqual(c.fingerprint(), b.fingerprint())

    def test_value_with_sd_and_fraction(self):
        s = P.Settings()
        s.constants_speed_of_light = (3e8, 5.0)
        self.assertEqual(s.constants_speed_of_light.std_dev, 5.0)
        s.constants_speed_of_light = Fraction(1, 4)
        self.assertEqual(float(s.constants_speed_of_light), 0.25)
        with self.assertRaises(P.EdlError):
            s.constants_speed_of_light = Fraction(1, 1 << 70)

    def test_wrong_key(self):
        s = P.Settings()
        with self.assertRaises(AttributeError):
            s.no_such_key = 1
        with self.assertRaises(P.EdlError) as ctx:
            s.set("constants.gravity", 1.0)
        self.assertEqual(ctx.exception.kind, "UnknownKey")
        self.assertEqual(ctx.exception.key, "constants.gravity")

    def test_env_file_does_not_change_environ(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / ".env"
            p.write_text("RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT=3e8\nOTHER=1\n")
            snapshot = os.environ.copy()
            s = P.load_env_file(p)
            self.assertEqual(os.environ.copy(), snapshot)
            self.assertEqual(float(s.constants_speed_of_light), 3e8)

    def test_function_argument(self):
        base = P.radiative_equilibrium_temperature(1e6, 0.8)
        s = P.Settings()
        s.constants_stefan_boltzmann_constant = 1e-8
        self.assertNotEqual(P.radiative_equilibrium_temperature(1e6, 0.8, settings=s), base)


def run_child(code, env_extra, cwd=None):
    env = {k: v for k, v in os.environ.items() if not k.startswith("RICEMATH_")}
    env.update(env_extra)
    env["PYTHONPATH"] = str(ROOT / "python")
    return subprocess.run([sys.executable, "-c", code], env=env, cwd=cwd, capture_output=True,
                          text=True, check=False)


class Sources(unittest.TestCase):
    def test_order_file_then_env_then_program(self):
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / "ricemath.yml"
            f.write_text("edl:\n  constants.speed_of_light: 3e8\n  vacuum_permittivity: 1e-11\n")
            code = ("import pyrmathedl as p;s=p.settings;"
                    "print(float(s.constants_speed_of_light), float(s.vacuum_permittivity));"
                    "s.constants_speed_of_light=2e8;print(float(p.settings.constants_speed_of_light))")
            r = run_child(code, {"RICEMATH_CONFIG": str(f),
                                 "RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT": "4e8"})
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(r.stdout.split("\n"), ["400000000.0 1e-11", "200000000.0", ""])

    def test_no_folder_search(self):
        with tempfile.TemporaryDirectory() as d:
            Path(d, "ricemath.yml").write_text("edl:\n  constants.speed_of_light: 3e8\n")
            r = run_child("import pyrmathedl as p;print(float(p.settings.constants_speed_of_light))",
                          {}, cwd=d)
            self.assertEqual(r.stdout.strip(), "299792458.0")

    def test_wrong_file_at_import_names_file_and_line(self):
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / "bad.yml"
            f.write_text("edl:\n  constants.gravity: 1\n")
            r = run_child("import pyrmathedl", {"RICEMATH_CONFIG": str(f)})
            self.assertNotEqual(r.returncode, 0)
            self.assertIn(f"{f}:2", r.stderr)
            self.assertIn("UnknownKey", r.stderr)

    def test_wrong_env_name_at_import(self):
        r = run_child("import pyrmathedl", {"RICEMATH_EDL_NO_SUCH": "1"})
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("UnknownKey", r.stderr)


class Threads(unittest.TestCase):
    def test_four_threads_own_settings(self):
        results = {}

        def work(i):
            s = P.Settings()
            for _ in range(200):
                s.constants_speed_of_light = 1e8 * (i + 1)
                assert float(s.constants_speed_of_light) == 1e8 * (i + 1)
                s.fingerprint()
                P.plasma_frequency(1e16, settings=s)
            results[i] = float(s.constants_speed_of_light)

        threads = [threading.Thread(target=work, args=(i,)) for i in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(results, {i: 1e8 * (i + 1) for i in range(4)})


if __name__ == "__main__":
    unittest.main()
