"""Run the worked examples of docs/pages/examples.md and compare their printed results.

Each `## ` section holds a ```rust block, a ```python block and a ```text block. The Rust block is
the body of `fn main` of a small cargo crate that depends on this library by path. The Python
block runs with the C library named by PYRMATHEDL_LIB. Both printed results must equal the
```text block. `--self-test` checks that a wrong number fails.
"""

import asyncio
import os
import pathlib
import re
import shutil
import sys
import tempfile
from itertools import pairwise

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs" / "pages" / "examples.md"
MARK = "<!-- user-page -->"
SECTION = re.compile(r"^## .*$", re.MULTILINE)
BLOCK = re.compile(r"^```(rust|python|text)\n(.*?)^```", re.MULTILINE | re.DOTALL)
DEBUG = ROOT / "target" / "debug"
CARGO = shutil.which("cargo") or "cargo"


def examples(text: str) -> list[dict[str, str]]:
    """Return the blocks of each example section, keyed by the block language."""
    starts = [m.start() for m in SECTION.finditer(text)] + [len(text)]
    out = []
    for begin, end in pairwise(starts):
        part = text[begin:end]
        blocks = dict(BLOCK.findall(part))
        if set(blocks) == {"rust", "python", "text"}:
            out.append(blocks)
    return out


def run_command(
    argv: list[str], cwd: pathlib.Path, env: dict[str, str] | None = None
) -> tuple[int, str, str]:
    """Run `argv` without a shell and return its exit code, stdout and stderr as text."""
    async def go() -> tuple[int, str, str]:
        pipe = asyncio.subprocess.PIPE
        proc = await asyncio.create_subprocess_exec(
            *argv, cwd=cwd, env=env, stdout=pipe, stderr=pipe
        )
        out, err = await proc.communicate()
        return proc.returncode or 0, out.decode("utf-8"), err.decode("utf-8")
    return asyncio.run(go())


def run_rust(body: str, work: pathlib.Path) -> str:
    """Build a small cargo crate that uses this library, run the Rust body and return its output."""
    crate = work / "crate"
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(
        '[package]\nname = "worked-example"\nversion = "0.0.0"\nedition = "2024"\n'
        '[dependencies]\nricemath-edl = { path = "' + str(ROOT) + '" }\n',
        encoding="utf-8",
    )
    lock = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    (crate / "Cargo.lock").write_text(lock, encoding="utf-8")
    (crate / "src" / "main.rs").write_text(
        "fn main() -> Result<(), Box<dyn core::error::Error>> {\n" + body + "\nOk(())\n}\n",
        encoding="utf-8",
    )
    code, out, err = run_command(
        [CARGO, "run", "--offline", "-q", "-j", "2", "--manifest-path", str(crate / "Cargo.toml"),
         "--target-dir", str(ROOT / "target")],
        work,
    )
    if code != 0:
        return "RUST BUILD OR RUN FAILED\n" + err
    return out


def run_python(body: str, work: pathlib.Path) -> str:
    """Run the Python body with the package of this repository and return its output."""
    source = work / "example.py"
    head = f"import sys\nsys.path.insert(0, {str(ROOT / 'python')!r})\n"
    source.write_text(head + body + "\n", encoding="utf-8")
    env = os.environ | {"PYRMATHEDL_LIB": str(DEBUG / "libricemath_edl_capi.so")}
    code, out, err = run_command([sys.executable, "-I", str(source)], work, env)
    return out + ("" if code == 0 else "PYTHON RUN FAILED\n" + err)


def check(text: str) -> list[str]:
    """Return the faults of the examples in `text`."""
    found = examples(text)
    out = [] if len(found) >= 3 else [f"examples: {len(found)} found, at least 3 needed"]
    with tempfile.TemporaryDirectory() as tmp:
        for n, block in enumerate(found, 1):
            work = pathlib.Path(tmp) / f"example{n}"
            work.mkdir()
            want = block["text"]
            for lang, got in (("rust", run_rust(block["rust"], work)),
                              ("python", run_python(block["python"], work))):
                if got != want:
                    out.append(f"example {n} ({lang}): expected\n{want}got\n{got}")
    return out


def self_test() -> None:
    """Check that a wrong number in an example makes the check fail."""
    text = PAGE.read_text(encoding="utf-8")
    faults = check(text)
    assert not faults, "the page must pass: " + "\n".join(faults)
    match = re.search(r"(?m)^```text\n([^\n]*?)([0-9])([^\n]*)\n```", text)
    assert match is not None, "an example result is on the page"
    digit = match.group(2)
    replacement = "0" if digit != "0" else "1"
    wrong = text[: match.start(2)] + replacement + text[match.end(2) :]
    assert check(wrong), "a wrong number must fail"
    print("worked examples self-test: ok")


def main() -> None:
    """Check the page: the mark, and each example's printed result."""
    text = PAGE.read_text(encoding="utf-8")
    if MARK not in text:
        sys.exit(f"{PAGE}: mark {MARK} missing")
    faults = check(text)
    if faults:
        sys.exit("\n".join(faults))
    print(f"worked examples: ok, {len(examples(text))} examples")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif sys.argv[1:]:
        sys.exit("usage: check_examples.py [--self-test]")
    else:
        main()
