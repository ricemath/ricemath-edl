"""Generate structured Python assistant examples from the existing plain API oracle rows.

Run after building the C library. check_assistant.py writes the runtime results and package copy.
"""

import ast
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAMES = frozenset(("mixture_coefficient", "within_deployment_limits", "wind_drift",
                   "landing_ellipse", "is_blacked_out"))


def arguments(name: str, body: str) -> dict:
    """Translate the Rust fixture arguments into the public Python argument names."""
    if name == "mixture_coefficient":
        gases = re.findall(r"(TR_R376_\w+), ([\d.]+)", body)
        return {"components": [[key.lower(), float(value)] for key, value in gases]}
    if name == "within_deployment_limits":
        mach, pressure, _ = body.split(", ")
        mach, pressure = float(mach), float(pressure)
        return {"mach": mach, "dynamic_pressure": pressure,
                "limits": {"mach_min": mach, "mach_max": mach,
                           "dynamic_pressure_min_pa": pressure,
                           "dynamic_pressure_max_pa": pressure}}
    values = ast.literal_eval("(" + body.replace("&", "") + ")")
    names = {"wind_drift": ("layer_heights", "descent_rates", "wind_east", "wind_north"),
             "landing_ellipse": ("covariance", "k"),
             "is_blacked_out": ("electron_density", "frequency")}[name]
    return dict(zip(names, values, strict=True))


def main() -> None:
    """Reuse oracle inputs and generate results with the assistant's example runner."""
    examples = {}
    for line in (ROOT / "tests/data/plain_api.tsv").read_text().splitlines():
        call, _ = line.split("\t", 1)
        name, body = call.split("(", 1)
        if name in NAMES:
            examples[name] = arguments(name, body[:-1])
    assert examples.keys() == NAMES
    path = ROOT / "docs/assistant/functions.json"
    data = json.loads(path.read_text())
    for entry in data["functions"]:
        if entry["function"] in NAMES:
            entry["example"] = {"arguments": examples[entry["function"]]}
    path.write_text(json.dumps(data, ensure_ascii=False) + "\n")
    environment = dict(os.environ, PYTHONPATH=str(ROOT / "python"))
    subprocess.run([sys.executable, str(ROOT / "tools/check_assistant.py"),
                    "pyrmathedl", "--write"], cwd=ROOT, env=environment, check=True)


if __name__ == "__main__":
    main()
