"""Run the examples of python/README.md and compare their output (the gate runs this).

The page has the mark `<!-- user-page -->`. Each ```python block runs in one shared namespace, in an
empty temporary folder. The ```text block that follows a python block holds its exact output.
Each public function must be named on the page. Use `--write` to print the outputs again.
"""
import contextlib
import io
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PAGE = ROOT / "python" / "README.md"
MARK = "<!-- user-page -->"
BLOCK = re.compile(r"```python\n(.*?)```(?:\n+```text\n(.*?)```)?", re.DOTALL)


def main() -> None:
    text = PAGE.read_text()
    if MARK not in text:
        sys.exit(f"{PAGE}: mark {MARK} missing")
    sys.path.insert(0, str(ROOT / "python"))
    import pyrmathedl  # pyright: ignore[reportMissingImports]

    for name in (n for n in pyrmathedl.functions.__all__ if not n.endswith("_batch")):
        if f"`{name}(" not in text and f"`{name}`" not in text:
            sys.exit(f"{PAGE}: function {name} is not on the page")
    space: dict = {}
    failures = []
    here = Path.cwd()
    with tempfile.TemporaryDirectory() as tmp:
        os.chdir(tmp)
        try:
            for n, m in enumerate(BLOCK.finditer(text), 1):
                out = io.StringIO()
                with contextlib.redirect_stdout(out):
                    exec(compile(m.group(1), f"README block {n}", "exec"), space)  # noqa: S102
                if "--write" in sys.argv:
                    print(f"--- block {n}\n{out.getvalue()}", end="")
                elif m.group(2) is not None and m.group(2) != out.getvalue():
                    failures.append(f"block {n}: expected\n{m.group(2)}got\n{out.getvalue()}")
                elif m.group(2) is None and out.getvalue():
                    failures.append(f"block {n}: prints text but has no ```text block")
        finally:
            os.chdir(here)
    if failures:
        sys.exit(f"{PAGE}: example output differs\n" + "\n".join(failures))


main()
