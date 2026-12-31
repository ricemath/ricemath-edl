"""Write task guide examples from the existing oracle-generated reference rows.

No expected numerical result is transcribed here. The reference generators are
entry_dynamics.py, heating.py, plasma.py and parachute.py in this folder.
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def example(data: str, name: str, unit: str, rust: str, python: str) -> str:
    """Render both calls and their expected output from the first reference row."""
    rows = (ROOT / "tests/data" / f"{data}.tsv").read_text(encoding="utf-8").splitlines()
    row = next(line.split("\t") for line in rows if line.startswith(name + "\t"))
    args = ", ".join(repr(float(value)) for value in row[1].split(","))
    result = f"{float(row[2]):.4f} {unit}\n"
    return (
        "## Rust\n\n```rust\n"
        + rust.replace("ARGS", args)
        + f'\n    println!("{{value:.4}} {unit}");\n}}\n```\n\n```text\n{result}```\n\n'
        + "## Python\n\n```python\nimport pyrmathedl as edl\n"
        + python.replace("ARGS", args)
        + f'\nprint(f"{{value:.4f}} {unit}")\n```\n\n```text\n{result}```\n'
    )


def main() -> None:
    """Update only the numerical example section of each task guide."""
    cases = (
        (
            "estimate-entry-drag",
            "entry_dynamics",
            "ballistic_coefficient",
            "kg/m^2",
            (
                "use ricemath_edl::entry::ballistic_coefficient;\n\nfn main() {\n"
                "    // Mass in kg, drag coefficient without units, reference area in m^2.\n"
                "    let value = ballistic_coefficient(ARGS).unwrap();"
            ),
            "value = edl.ballistic_coefficient(ARGS)",
        ),
        (
            "estimate-stagnation-heating",
            "heating",
            "convective_mars",
            "W/m^2",
            (
                "use ricemath_edl::heating::{convective_heat_flux, SUTTON_GRAVES_MARS};\n\n"
                "fn main() {\n    // Density in kg/m^3, speed in m/s, nose radius in m.\n"
                "    let value = convective_heat_flux(ARGS, &SUTTON_GRAVES_MARS).unwrap();"
            ),
            'value = edl.convective_heat_flux(ARGS, calibration="sutton_graves_mars")',
        ),
        (
            "find-plasma-frequency",
            "plasma",
            "plasma_frequency",
            "Hz",
            (
                "use ricemath_edl::plasma::plasma_frequency;\n\nfn main() {\n"
                "    // Electron number density in 1/m^3.\n"
                "    let value = plasma_frequency(ARGS).unwrap();"
            ),
            "value = edl.plasma_frequency(ARGS)",
        ),
        (
            "estimate-parachute-descent",
            "parachute",
            "descent_rate",
            "m/s",
            (
                "use ricemath_edl::parachute::descent_rate;\n\nfn main() {\n"
                "    // Mass in kg, gravity in m/s^2, density in kg/m^3, drag area in m^2.\n"
                "    let value = descent_rate(ARGS).unwrap();"
            ),
            "value = edl.descent_rate(ARGS)",
        ),
    )
    for slug, data, name, unit, rust, python in cases:
        path = ROOT / "docs/guide" / f"{slug}.md"
        text = path.read_text(encoding="utf-8")
        before, rest = text.split("<!-- oracle-example -->\n", 1)
        _, after = rest.split("<!-- /oracle-example -->", 1)
        path.write_text(
            before
            + "<!-- oracle-example -->\n"
            + example(data, name, unit, rust, python)
            + "<!-- /oracle-example -->"
            + after,
            encoding="utf-8",
        )


if __name__ == "__main__":
    main()
