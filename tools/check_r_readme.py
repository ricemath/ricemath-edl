"""Run the examples of r/README.md and compare their output (the gate runs this).

The page has the mark `<!-- user-page -->`. Each ```r block runs in one R session. The ```text block
that follows an r block holds its exact output. Each public function must be named on the page.
Use `--write` to print the outputs again.
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PAGE = ROOT / "r" / "README.md"
MARK = "<!-- user-page -->"
BLOCK = re.compile(r"```r\n(.*?)```(?:\n+```text\n(.*?)```)?", re.DOTALL)


def main() -> None:
    text = PAGE.read_text()
    if MARK not in text:
        sys.exit(f"{PAGE}: mark {MARK} missing")
    names = re.findall(r"^(\w+) <- function", (ROOT / "r/R/functions.R").read_text(), re.MULTILINE)
    for name in names:
        if f"`{name}(" not in text:
            sys.exit(f"{PAGE}: function {name} is not on the page")
    blocks = list(BLOCK.finditer(text))
    with tempfile.TemporaryDirectory() as tmp:
        script = Path(tmp) / "page.R"
        parts = [f'cat("@@BLOCK {n}\\n")\n{m.group(1)}' for n, m in enumerate(blocks, 1)]
        script.write_text("\n".join(parts))
        run = subprocess.run(
            ["sh", str(ROOT / "tools/check_r.sh"),
             f'source("{script}", echo = FALSE, print.eval = TRUE)'],
            capture_output=True, text=True, check=False)
    if run.returncode != 0:
        sys.exit(f"{PAGE}: the examples failed\n{run.stdout}{run.stderr}")
    outputs = re.split(r"@@BLOCK \d+\n", run.stdout)[1:]
    failures = []
    for n, (m, out) in enumerate(zip(blocks, outputs), 1):
        if "--write" in sys.argv:
            print(f"--- block {n}\n{out}", end="")
        elif m.group(2) is not None and m.group(2) != out:
            failures.append(f"block {n}: expected\n{m.group(2)}got\n{out}")
        elif m.group(2) is None and out:
            failures.append(f"block {n}: prints text but has no ```text block")
    if failures:
        sys.exit(f"{PAGE}: example output differs\n" + "\n".join(failures))


main()
