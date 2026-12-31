"""Run task guide Rust and Python blocks and compare each displayed result.

Each example is a complete program. A text block immediately after it is the
expected standard output, following the Python README example convention.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BLOCK = re.compile(r"^```([^\n]*)\n(.*?)^```[ \t]*$", re.MULTILINE | re.DOTALL)
LINK = re.compile(r"\]\(([^)#]+\.md)(?:#[^)]*)?\)")


def pages() -> list[Path]:
    """Require an index entry for every task guide and both complete examples."""
    folder = ROOT / "docs/guide"
    index = (folder / "index.md").read_text(encoding="utf-8")
    if "## Which function do I need?" not in index:
        msg = "guide index: missing question section"
        raise ValueError(msg)
    links = {folder / name for name in LINK.findall(index)}
    uncertainty = folder / "numbers-with-an-uncertainty.md"
    if uncertainty.is_file() and uncertainty not in links:
        msg = "guide index: missing uncertainty guide link"
        raise ValueError(msg)
    for path in links:
        if not path.is_file():
            msg = f"guide index: missing linked page: {path.name}"
            raise ValueError(msg)
    found = sorted(set(folder.glob("*.md")) - {folder / "index.md", uncertainty})
    if not 4 <= len(found) <= 8:
        msg = "guide index: expected four to eight task guides"
        raise ValueError(msg)
    for path in found:
        if path not in links:
            msg = f"guide index: unlinked guide: {path.name}"
            raise ValueError(msg)
    return found


def blocks(text: str) -> list[tuple[str, str]]:
    """Reject missing output blocks and unsupported or unpaired code blocks."""
    found = BLOCK.findall(text)
    if [language for language, _ in found] != ["rust", "text", "python", "text"]:
        msg = "each task guide needs Rust/output and Python/output blocks"
        raise ValueError(msg)
    if text.count("```") != 2 * len(found):
        msg = "unclosed code block"
        raise ValueError(msg)
    return found


def build() -> tuple[Path, Path, Path]:
    """Find the freshly built Rust and C libraries from Cargo's artifact records."""
    output = subprocess.run(
        [
            "/usr/bin/env",
            "nice",
            "-n",
            "10",
            "cargo",
            "build",
            "-j",
            "2",
            "--offline",
            "--locked",
            "-p",
            "ricemath-edl",
            "-p",
            "ricemath-edl-capi",
            "--message-format=json",
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=45,
    ).stdout
    files = [
        Path(name)
        for line in output.splitlines()
        for record in (json.loads(line),)
        if record.get("reason") == "compiler-artifact"
        for name in record["filenames"]
    ]
    rust = next(
        path
        for path in files
        if (path.name == "libricemath_edl.rlib" or path.name.startswith("libricemath_edl-"))
        and path.suffix == ".rlib"
    )
    native = next(
        path
        for path in files
        if "ricemath_edl_capi" in path.name and path.suffix in {".so", ".dylib", ".dll"}
    )
    libm = next(
        path for path in files if path.name.startswith("liblibm") and path.suffix == ".rlib"
    )
    return rust, native, libm


def execute(text: str, folder: Path, libraries: tuple[Path, Path, Path]) -> list[str]:
    """Run each language in a temporary folder with the freshly built library."""
    rust, native, dependency = libraries
    shutil.copy2(rust, folder / "libricemath_edl.rlib")
    shutil.copy2(dependency, folder / dependency.name)
    source = folder / "guide.rs"
    rust_block, _, python_block, _ = blocks(text)
    source.write_text(rust_block[1], encoding="utf-8")
    # Temporary folders do not inherit the checkout toolchain override.
    compiler_env = os.environ.copy()
    toolchain = tomllib.loads((ROOT / "rust-toolchain.toml").read_text(encoding="utf-8"))
    compiler_env.setdefault("RUSTUP_TOOLCHAIN", toolchain["toolchain"]["channel"])
    subprocess.run(
        [
            "/usr/bin/env",
            "rustc",
            "--edition=2024",
            "guide.rs",
            "--extern",
            "ricemath_edl=libricemath_edl.rlib",
            "-L",
            "dependency=.",
            "-o",
            "guide.exe",
        ],
        cwd=folder,
        capture_output=True,
        text=True,
        check=True,
        timeout=15,
        env=compiler_env,
    )
    rust_output = subprocess.run(
        ["./guide.exe"],
        cwd=folder,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    ).stdout
    # Supply the checkout package explicitly; -I ignores PYTHONPATH.
    script = folder / "guide.py"
    script.write_text(
        f"import sys; sys.path.insert(0, {str(ROOT / 'python')!r})\n" + python_block[1],
        encoding="utf-8",
    )
    env = {key: value for key, value in os.environ.items() if not key.startswith("RICEMATH_")}
    env["PYRMATHEDL_LIB"] = str(native)
    python_output = subprocess.run(
        [
            sys.executable,
            "-I",
            "guide.py",
        ],
        cwd=folder,
        env=env,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    ).stdout
    return [rust_output, python_output]


def compare(text: str, outputs: list[str]) -> None:
    """Fail when any output differs, including a changed numerical result."""
    expected = [body for language, body in blocks(text) if language == "text"]
    for language, want, got in zip(("Rust", "Python"), expected, outputs, strict=True):
        if want != got:
            msg = f"{language} result differs: expected {want!r}, got {got!r}"
            raise ValueError(msg)


def reject_wrong_results(text: str, outputs: list[str]) -> None:
    """Change each displayed result independently and require the check to fail."""
    for match in (match for match in BLOCK.finditer(text) if match[1] == "text"):
        changed = re.sub(r"\d", lambda digit: str((int(digit[0]) + 1) % 10), match[2], count=1)
        if changed == match[2]:
            msg = "self-test needs a numerical output"
            raise ValueError(msg)
        wrong = text[: match.start(2)] + changed + text[match.end(2) :]
        try:
            compare(wrong, outputs)
        except ValueError:
            continue
        msg = "a wrong displayed result was accepted"
        raise ValueError(msg)


def main() -> None:
    """Check the indexed guides and optionally exercise wrong-result rejection."""
    if sys.argv[1:] not in ([], ["--self-test"]):
        sys.exit("usage: document_examples.py [--self-test]")
    guides = pages()
    libraries = build()
    with tempfile.TemporaryDirectory(prefix="edl-guide-") as temporary:
        for path in guides:
            text = path.read_text(encoding="utf-8")
            try:
                outputs = execute(text, Path(temporary), libraries)
                compare(text, outputs)
                if "--self-test" in sys.argv:
                    reject_wrong_results(text, outputs)
            except subprocess.CalledProcessError as error:
                msg = f"{path.name}: command failed\n{error.stdout}{error.stderr}"
                raise RuntimeError(msg) from error
            except ValueError as error:
                msg = f"{path.name}: {error}"
                raise ValueError(msg) from error
    print(f"guide examples: ok, {len(guides)} guides, {2 * len(guides)} programs")
    if "--self-test" in sys.argv:
        print("wrong results: rejected")


if __name__ == "__main__":
    main()
