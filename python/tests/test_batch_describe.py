"""Tests of `Settings.describe` and of the `_batch` array calls."""
# pyright: reportAttributeAccessIssue=false, reportCallIssue=false
import sys
import tempfile
import unittest
from array import array
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathedl as P


class Describe(unittest.TestCase):  # noqa
    def test_default_rows(self):
        rows = P.Settings().describe(as_dict=True)
        row = rows["standard_gravity"]
        self.assertEqual(row["value"], 9.80665)
        self.assertEqual(row["unit"], "m s^-2")
        self.assertEqual(row["origin"], "default")
        self.assertIn("CGPM", row["citation"])
        self.assertIn("constants.speed_of_light", rows)
        self.assertEqual(rows["vacuum_permittivity"]["std_dev"], 1.4e-21)

    def test_origins(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "ricemath.yml"
            path.write_text("edl:\n  standard_gravity: 9.8\n  constants:\n    speed_of_light: 3e8\n")
            s = P.Settings.from_file(path)
        s.apply_env({"RICEMATH_EDL_VACUUM_PERMITTIVITY": "9e-12"})
        s.set("constants.proton_mass", (1.0e-27, 1.0e-30))
        rows = s.describe(as_dict=True)
        self.assertTrue(rows["standard_gravity"]["origin"].endswith("ricemath.yml:2"))
        self.assertTrue(rows["constants.speed_of_light"]["origin"].endswith("ricemath.yml:4"))
        self.assertEqual(rows["vacuum_permittivity"]["origin"],
                         "environment variable RICEMATH_EDL_VACUUM_PERMITTIVITY")
        self.assertEqual(rows["constants.proton_mass"]["origin"], "program")
        self.assertEqual(rows["constants.proton_mass"]["std_dev"], 1.0e-30)
        self.assertEqual(s.copy().describe(as_dict=True), rows)

    def test_text(self):
        text = P.Settings().describe()
        self.assertIsInstance(text, str)
        self.assertIn("standard_gravity = 9.80665", text)
        self.assertIn("from default", text)
        self.assertIn("citation: CGPM", text)

    def test_failed_apply_keeps_origin(self):
        s = P.Settings()
        with self.assertRaises(P.EdlError):
            s.apply_yaml("edl:\n  standard_gravity: nope\n")
        self.assertEqual(s.describe(as_dict=True)["standard_gravity"]["origin"], "default")


class Batch(unittest.TestCase):  # noqa
    def test_same_as_scalar(self):
        out = P.canopy_diameter_batch([10.0, 20.0], array("d", [1.5, 1.5]))
        self.assertIsInstance(out, array)
        self.assertEqual(list(out), [P.canopy_diameter(10.0, 1.5), P.canopy_diameter(20.0, 1.5)])

    def test_buffer_object(self):
        view = memoryview(array("d", [1e18, 2e18]))
        out = P.plasma_frequency_batch(view)
        self.assertEqual(list(out), [P.plasma_frequency(1e18), P.plasma_frequency(2e18)])
        out = P.plasma_frequency_batch(memoryview(array("f", [1.0, 2.0])))
        self.assertEqual(len(out), 2)

    def test_settings_and_calibration(self):
        s = P.Settings()
        s.vacuum_permittivity = 9e-12  # noqa
        self.assertEqual(P.plasma_frequency_batch([1e18], settings=s)[0],
                         P.plasma_frequency(1e18, settings=s))
        key = "sutton_graves_mars"
        self.assertEqual(P.convective_heat_flux_batch([1e-3], [7000.0], [0.5], calibration=key)[0],
                         P.convective_heat_flux(1e-3, 7000.0, 0.5, calibration=key))

    def test_errors(self):
        with self.assertRaises(P.EdlError) as ctx:
            P.canopy_diameter_batch([10.0, -1.0], [1.5, 1.5])
        self.assertEqual(ctx.exception.index, 1)
        with self.assertRaises(P.EdlError) as ctx:
            P.canopy_diameter_batch([1.0], [1.5, 1.5])
        self.assertEqual(ctx.exception.kind, "LengthMismatch")
        self.assertEqual(len(P.canopy_diameter_batch([], [])), 0)


if __name__ == "__main__":
    unittest.main()
