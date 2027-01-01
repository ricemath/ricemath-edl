"""Serialize the existing oracle-generated record replays as R test data.

Run after tools/oracle/perl_gaps.py. No new mathematical reference values are introduced.
"""
import json
from pathlib import Path


def r_value(value: object) -> str:
    """Represent JSON data using R lists and scalar literals for dget."""
    if isinstance(value, dict):
        items = (json.dumps(k) + " = " + r_value(v) for k, v in value.items())
        return "list(" + ",\n".join(items) + ")"
    if isinstance(value, list):
        return "list(" + ", ".join(r_value(v) for v in value) + ")"
    if isinstance(value, str):
        return json.dumps(value)
    return repr(value)


def main() -> None:
    """Write the R fixture from the shared C ABI replay data."""
    data = json.loads(Path("tests/data/perl_gaps.json").read_text())
    target = Path("r/tests/fixtures/records.R")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(r_value(data) + "\n")


if __name__ == "__main__":
    main()
