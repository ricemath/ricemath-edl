"""Compile, link and run each complete C program of docs/c-api.md and compare its output.

Usage: check_c_page.py LIBRARY.a
A complete program is a ```c block with `int main`. The ```text block after it is its output.
The check fails when the page has no complete program.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FENCE = re.compile(r"```(\w*)\n(.*?)```", re.DOTALL)


def programs(text: str) -> list[tuple[str, str]]:
    """Return the pairs of a complete program and its expected output."""
    blocks = FENCE.findall(text)
    return [
        (code, blocks[i + 1][1])
        for i, (kind, code) in enumerate(blocks[:-1])
        if kind == "c" and "int main" in code and blocks[i + 1][0] == "text"
    ]


def run(code: str, library: str, work: Path) -> str:
    """Compile and link a program with the C library, run it, and return its output."""
    source, binary = work / "page.c", work / "page"
    source.write_text(code, encoding="utf-8")
    flags = ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", f"-I{ROOT / 'capi/include'}"]
    libs = [library, "-lm", "-ldl", "-lpthread", "-o", str(binary)]
    subprocess.run(["cc", *flags, str(source), *libs], check=True)  # noqa: S603, S607
    return subprocess.run([str(binary)], capture_output=True, text=True, check=True).stdout  # noqa: S603


def main() -> None:
    """Check each program of the page."""
    found = programs((ROOT / "docs/c-api.md").read_text(encoding="utf-8"))
    if not found:
        sys.exit("docs/c-api.md has no complete C program")
    with tempfile.TemporaryDirectory() as tmp:
        for number, (code, expected) in enumerate(found, 1):
            got = run(code, sys.argv[1], Path(tmp))
            if got != expected:
                sys.exit(f"program {number} of docs/c-api.md: output differs\n{got}")
    print(f"c page: good, {len(found)} programs")


if __name__ == "__main__":
    main()
