"""Generate Perl FFI replay data using the repository's built C library.

Existing high precision scalar rows supply batch references. Record replays check
marshalling against the C ABI; they do not independently validate its mathematics.
Run from the repository root with the shared library path as the sole argument.
"""

import ctypes as ct
import json
import sys
from pathlib import Path


def scalar_rows() -> tuple[list, list]:
    """Read batch and wind inputs from the existing high precision fixtures."""
    rows = []
    batches = {
        "ballistic_entry_speed",
        "convective_mars",
        "convective_air",
        "canopy_diameter",
        "descent_rate",
        "drag_area_for_rate",
        "filling_time",
        "plasma_attenuation_db_per_m",
        "plasma_frequency",
    }
    drift = None
    for path in sorted(Path("tests/data").glob("*.tsv")):
        for line in path.read_text().splitlines():
            columns = line.split("\t")
            if len(columns) < 3:
                continue
            name, inputs, value, *_ = columns
            if name in batches:
                fn = "convective_heat_flux" if name.startswith("convective_") else name
                options = {}
                if name.startswith("convective_"):
                    options["calibration"] = (
                        "sutton_graves_mars" if name.endswith("mars") else "tr_r376_air"
                    )
                rows.append(
                    {
                        "name": fn,
                        "inputs": [float(x) for x in inputs.split(",")],
                        "value": float(value),
                        "options": options,
                    }
                )
            if name == "drift_cov":
                drift = [[float(x) for x in group.split(";")] for group in inputs.split("|")]
    if drift is None:
        message = "missing drift_cov fixture for Perl wind replay"
        raise ValueError(message)
    return rows, drift


def generate(library: str) -> dict:
    """Read scalar fixtures and replay record cases through C."""
    lib = ct.CDLL(library)
    detail = ct.create_string_buffer(56)

    def call(name: str, args: list, out: ct.Array) -> list:
        fn = getattr(lib, "rm_edl_" + name)
        fn.argtypes = [type(arg) for arg in args] + [type(out), type(detail)]
        fn.restype = ct.c_int32
        status = fn(*args, out, detail)
        if status:
            message = f"{name}: status {status}"
            raise ValueError(message)
        return list(out)

    rows, drift = scalar_rows()
    heights, rates, east, north = drift[:4]
    arrays = [(ct.c_double * len(x))(*x) for x in (heights, rates, east, north)]
    wind = call("parachute_wind_drift", [*arrays, ct.c_size_t(len(heights))], (ct.c_double * 3)())
    covariance = [4.0, 1.0, 1.0, 2.0]
    k = 2.0
    ellipse = call(
        "parachute_landing_ellipse",
        [(ct.c_double * 4)(*covariance), ct.c_double(k)],
        (ct.c_double * 4)(),
    )
    limits = [0.5, 2.0, 100.0, 800.0]
    checks = []
    for mach, pressure in ((1.0, 500.0), (0.3, 900.0), (0.5, 800.0), (2.0, 100.0)):
        flags = call(
            "parachute_within_deployment_limits",
            [ct.c_double(mach), ct.c_double(pressure), (ct.c_double * 4)(*limits)],
            (ct.c_int32 * 5)(),
        )
        checks.append({"inputs": [mach, pressure], "flags": flags})
    keys = [b"tr_r376_co2", b"tr_r376_n2"]
    fractions = [0.5, 0.5]
    mixture = call(
        "heating_mixture_coefficient",
        [
            (ct.c_char_p * 2)(*keys),
            (ct.c_size_t * 2)(*(len(x) for x in keys)),
            (ct.c_double * 2)(*fractions),
            ct.c_size_t(2),
        ],
        (ct.c_double * 2)(),
    )
    blackout = []
    for density, frequency in ((1e17, 1e9), (1e12, 1e10), (0.0, 1e9)):
        flag = call(
            "plasma_is_blacked_out",
            [ct.c_double(density), ct.c_double(frequency)],
            (ct.c_int32 * 1)(),
        )[0]
        blackout.append({"inputs": [density, frequency], "flag": flag})
    return {
        "batches": rows,
        "wind": {"inputs": [heights, rates, east, north], "values": wind},
        "ellipse": {"covariance": [covariance[:2], covariance[2:]], "k": k, "values": ellipse},
        "limits": {"values": limits, "checks": checks},
        "mixture": {"keys": [x.decode() for x in keys], "fractions": fractions, "values": mixture},
        "blackout": blackout,
        "invalid": {
            "unknown_keys": ["unknown"],
            "unit_fraction": [1],
            "bad_covariance": [[1, 2], [2, 1]],
            "short_covariance": [[1]],
            "scale": 1,
            "mach": "nan",
            "pressure": 1,
            "negative_density": -1,
            "frequency": 1,
        },
        "settings_fraction": ["constants.electron_mass", 1, 1],
    }


def main() -> None:
    """Write the generated replay inputs and expected outputs."""
    data = generate(sys.argv[1])
    Path("tests/data/perl_gaps.json").write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
