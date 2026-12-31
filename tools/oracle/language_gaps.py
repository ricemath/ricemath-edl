"""Generate a small language-coverage tree from the repository's C function names."""

import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main() -> None:
    """Write two C declarations and empty language sources into the caller's tree."""
    checker = runpy.run_path(str(ROOT / "tools/check_language_functions.py"))
    names = checker["functions"](ROOT)[:2]
    target = Path(sys.argv[1])
    header = target / "capi/include/ricemath_edl.h"
    header.parent.mkdir(parents=True)
    header.write_text(
        "".join(f"double rm_edl_{name}(void);\n" for name in names), encoding="utf-8"
    )
    for language, suffix in (("go", ".go"), ("java", ".java")):
        folder = target / language
        folder.mkdir()
        (folder / ("api" + suffix)).write_text("", encoding="utf-8")
    print("\n".join(names))


if __name__ == "__main__":
    main()
