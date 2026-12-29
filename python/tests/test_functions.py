"""Tests of the generated functions: reference replay, exact input, invalid input, uncertain form."""
# pyright: reportAttributeAccessIssue=false, reportCallIssue=false, reportGeneralTypeIssues=false
import ctypes as C
import inspect
import math
import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathedl as P
from pyrmathedl import _native as N

# fixture row name -> (function, calibration key, part of a complex result)
ROWS = {"convective_mars": ("convective_heat_flux", "sutton_graves_mars", None),
        "convective_air": ("convective_heat_flux", "tr_r376_air", None),
        "convective_enthalpy_air": ("convective_heat_flux_enthalpy", "tr_r376_air", None),
        "fay_riddell": ("fay_riddell_heat_flux", None, None),
        "venus_low": ("radiative_heat_flux_venus", None, None),
        "venus_high": ("radiative_heat_flux_venus", None, None),
        "plasma_refractive_index_re": ("plasma_refractive_index", None, "real"),
        "plasma_refractive_index_im": ("plasma_refractive_index", None, "imag")}


def rows():
    for f in sorted((ROOT / "tests" / "data").glob("*.tsv")):
        for line in f.read_text().splitlines():
            cols = line.split("\t")
            if line.startswith("#") or len(cols) < 3 or cols[0].startswith(("setting_", "check_")):
                continue
            if cols[0] == "drift_cov":
                continue
            yield cols[0], [float(x) for x in cols[1].split(",")], float(cols[2]), \
                [float(x) for x in cols[3].split(",")] if len(cols) > 3 else []


def bits(x):
    return struct.pack("<d", x)


def run(name, x, key=None):
    fn = getattr(P, name)
    return fn(*x, calibration=key) if key else fn(*x)


class Replay(unittest.TestCase):
    def test_reference_rows(self):
        count = 0
        for name, x, value, grad in rows():
            fn, key, part = ROWS.get(name, (name, None, None))
            if not hasattr(P, fn):
                continue
            with self.subTest(name=name, x=x):
                got = run(fn, x, key)
                if part:
                    got = getattr(got, part)
                self.assertAlmostEqual(got, value, delta=abs(value) * 1e-12 + 1e-300)
                count += 1
        self.assertGreater(count, 30)

    def test_bits_of_the_c_call(self):
        det, out = N.Detail(), C.c_double(0)
        cases = [("rm_edl_plasma_debye_length", P.debye_length, (6000.0, 1e18)),
                 ("rm_edl_parachute_descent_rate", P.descent_rate, (100.0, 9.80665, 1.225, 40.0)),
                 ("rm_edl_heating_newtonian_velocity_gradient", P.newtonian_velocity_gradient,
                  (0.5, 1.0e5, 1.0e3, 0.01))]
        for sym, fn, args in cases:
            f = getattr(N.lib, sym)
            f.restype = C.c_int32
            f.argtypes = [C.c_double] * len(args) + [C.POINTER(C.c_double), C.c_void_p]
            self.assertEqual(f(*args, C.byref(out), C.byref(det)), 0, sym)
            self.assertEqual(bits(fn(*args)), bits(out.value), sym)


class Forms(unittest.TestCase):
    def test_exact_input_gives_plain_value(self):
        for name, x, value, _ in rows():
            fn, key, part = ROWS.get(name, (name, None, None))
            if not hasattr(P, fn) or part:
                continue
            plain = run(fn, x, key)
            u = run(fn, [P.Measured(v, 0.0) for v in x], key)
            self.assertIsInstance(plain, float)
            self.assertNotIsInstance(plain, P.Measured)
            self.assertIsInstance(u, P.Uncertain)
            self.assertEqual(bits(u.value), bits(plain), name)

    def test_uncertain_has_std_dev_and_warning(self):
        r = P.canopy_diameter(P.Measured(40.0, 1.0), P.Measured(0.8, 0.02))
        self.assertGreater(r.std_dev, 0.0)
        self.assertIsNone(r.warning)
        self.assertEqual(r.value, float(r))

    def test_correlation_changes_std_dev(self):
        args = (P.Measured(40.0, 1.0), P.Measured(0.8, 0.02))
        a = P.canopy_diameter(*args, correlation=[[1, 0], [0, 1]])
        b = P.canopy_diameter(*args, correlation=[[1, 0.9], [0.9, 1]])
        c = P.canopy_diameter(*args)
        self.assertEqual(a.std_dev, c.std_dev)
        self.assertNotEqual(a.std_dev, b.std_dev)
        with self.assertRaises(P.EdlError):
            P.canopy_diameter(*args, correlation=[[1, 2], [2, 1]])
        with self.assertRaises(P.EdlError):
            P.canopy_diameter(*args, correlation=[[1]])

    def test_settings_keyword_and_module_object(self):
        s = P.Settings()
        s.set("vacuum_permittivity", 9e-12)
        self.assertNotEqual(P.debye_length(6000.0, 1e18, settings=s), P.debye_length(6000.0, 1e18))
        self.assertEqual(P.debye_length(6000.0, 1e18), P.debye_length(6000.0, 1e18, settings=P.settings))

    def test_calibration_key(self):
        a = P.convective_heat_flux(1e-4, 5e3, 1.0, calibration="sutton_graves_mars")
        b = P.convective_heat_flux(1e-4, 5e3, 1.0, calibration="tr_r376_air")
        self.assertNotEqual(a, b)
        with self.assertRaises(P.EdlError):
            P.convective_heat_flux(1e-4, 5e3, 1.0, calibration="no_such_set")
        with self.assertRaises(TypeError):
            P.convective_heat_flux(1e-4, 5e3, 1.0)

    def test_refractive_index_forms(self):
        z = P.plasma_refractive_index(1e17, 1e10, 1e9)
        self.assertIsInstance(z, complex)
        re, im = P.plasma_refractive_index(P.Measured(1e17, 1e15), 1e10, 1e9)
        self.assertEqual(re.value, z.real)
        self.assertEqual(im.value, z.imag)

    def test_wrong_argument_count(self):
        with self.assertRaises(TypeError):
            P.canopy_diameter(1.0)


class Invalid(unittest.TestCase):
    def test_one_invalid_input_for_each_function(self):
        for name in P.functions.__all__:
            if name.endswith("_batch"):  # tested in test_batch_describe.py
                continue
            fn = getattr(P, name)
            params = [p for p in inspect.signature(fn).parameters.values()
                      if p.kind is p.POSITIONAL_OR_KEYWORD]
            kw = {}
            if "calibration" in inspect.signature(fn).parameters:
                kw["calibration"] = {"convective_heat_flux": "tr_r376_air",
                                     "convective_heat_flux_enthalpy": "tr_r376_air"}.get(name)
            kw = {k: v for k, v in kw.items() if v}
            with self.subTest(name):
                with self.assertRaises(P.EdlError):
                    fn(*([math.nan] + [1.0] * (len(params) - 1)), **kw)
                with self.assertRaises(P.EdlError):
                    fn(*([P.Measured(math.nan, 0.0)] + [1.0] * (len(params) - 1)), **kw)

    def test_negative_std_dev(self):
        with self.assertRaises(P.EdlError):
            P.canopy_diameter(P.Measured(40.0, -1.0), 0.8)

    def test_docstrings(self):
        for name in P.functions.__all__:
            if name.endswith("_batch"):  # the array form refers to the doc of its function
                self.assertIn("Array form", getattr(P, name).__doc__, name)
                continue
            doc = getattr(P, name).__doc__
            for word in ("Units:", "Source:", "Example:"):
                self.assertIn(word, doc, name)


if __name__ == "__main__":
    unittest.main()
