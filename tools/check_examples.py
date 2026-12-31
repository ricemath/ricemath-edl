"""Run the worked examples of docs/pages/examples.md and compare their printed results (the gate runs this).

Each `## ` section holds a ```rust block, a ```python block and a ```text block. The Rust block is
the body of `fn main`; it is compiled with rustc against target/debug (run `cargo build --lib` and
`cargo build -p ricemath-edl-capi` first). The Python block runs with the C library named by
PYRMATHEDL_LIB. Both printed results must equal the ```text block. `--self-test` checks that a wrong
number fails.
"""

import os
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs" / "pages" / "examples.md"
MARK = "<!-- user-page -->"
SECTION = re.compile(r"^## .*$", re.MULTILINE)
BLOCK = re.compile(r"^```(rust|python|text)\n(.*?)^```", re.MULTILINE | re.DOTALL)
DEBUG = ROOT / "target" / "debug"


def examples(text: str) -> list[dict[str, str]]:
    """Return the blocks of each example section, keyed by the block language."""
    starts = [m.start() for m in SECTION.finditer(text)] + [len(text)]
    out = []
    for begin, end in zip(starts, starts[1:]):
        part = text[begin:end]
        blocks = {lang: body for lang, body in BLOCK.findall(part)}
        if set(blocks) == {"rust", "python", "text"}:
            out.append(blocks)
    return out


def run_rust(body: str, work: pathlib.Path) -> str:
    """Compile the Rust body with rustc against the library and return its output."""
    source = work / "main.rs"
    source.write_text(
        "fn main() -> Result<(), Box<dyn core::error::Error>> {\n" + body + "\nOk(())\n}\n",
        encoding="utf-8",
    )
    exe = work / "example-rust"
    build = subprocess.run(
        [
            "rustc", "--edition", "2024", "-o", str(exe), str(source),
            "-L", f"dependency={DEBUG / 'deps'}",
            "--extern", f"ricemath_edl={DEBUG / 'libricemath_edl.rlib'}",
        ],
        capture_output=True, text=True, check=False,
    )
    if build.returncode != 0:
        return "RUST BUILD FAILED\n" + build.stderr
    run = subprocess.run([str(exe)], capture_output=True, text=True, check=False)
    return run.stdout + ("" if run.returncode == 0 else "RUST RUN FAILED\n" + run.stderr)


def run_python(body: str, work: pathlib.Path) -> str:
    """Run the Python body with the package of this repository and return its output."""
    source = work / "example.py"
    head = f"import sys\nsys.path.insert(0, {str(ROOT / 'python')!r})\n"
    source.write_text(head + body + "\n", encoding="utf-8")
    env = dict(os.environ, PYRMATHEDL_LIB=str(DEBUG / "libricemath_edl_capi.so"))
    run = subprocess.run(
        [sys.executable, "-I", str(source)], capture_output=True, text=True,
        check=False, cwd=work, env=env,
    )
    return run.stdout + ("" if run.returncode == 0 else "PYTHON RUN FAILED\n" + run.stderr)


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
    assert check(text) == [], "the page must pass"
    wrong = text.replace("descent rate: 6.33 m/s", "descent rate: 6.34 m/s", 1)
    assert wrong != text, "the test number is on the page"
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
