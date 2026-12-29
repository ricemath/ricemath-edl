"""Check the form of each user page (a page with the user-page mark)."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-edl/blob/main/"
LANGUAGES = (
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "perl/README.md"),
    ("Java", "java/README.md"),
    ("Ada", "ada/README.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("COBOL", "cobol/README.md"),
    ("MATLAB and Octave", "matlab/README.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "excel/README.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
)
LANGUAGES_LINE = "**Languages:** " + " | ".join(
    f"[{name}]({BASE}{path})" for name, path in LANGUAGES
)
PREPARATION = "<!-- package: in preparation -->"
NEEDED = (
    "README.md", "docs/pages/functions.md", "docs/pages/under-construction.md",
    "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
)
FOLDERS = {
    "capi": ("docs/c-api.md",),
    "wasm": ("wasm/js/README.md",),
    "python": ("python/README.md",),
    "go": ("go/README.md",),
    "ada": ("ada/README.md", "docs/ada.md"),
    "r": ("r/README.md",),
    "java": ("java/README.md",),
    "kotlin": ("kotlin/README.md",),
    "php": ("php/README.md",),
    "swift": ("swift/README.md",),
    "vb": ("vb/README.md",),
    "csharp": ("csharp/README.md",),
    "fortran": ("fortran/README.md",),
    "cobol": ("cobol/README.md",),
    "perl": ("perl/README.md", "docs/perl.md"),
    "matlab": ("matlab/README.md", "docs/matlab.md"),
    "excel": ("excel/README.md", "docs/excel.md"),
    "excel-xll": ("excel-xll/README.md", "docs/excel-xll.md"),
}
PARTS = ("**Languages:**", "justanyone.com", "LICENSE-MIT", "LICENSE-APACHE")
BANNED = re.compile(r"factory-progress|\bdev-0\d\d\b|PLAN\.md|/home/")


def faults(label: str, text: str) -> list[str]:
    """Return the faults of one page."""
    out = [f"{label}: missing: {part}" for part in (MARK, *PARTS) if part not in text]
    out += [f"{label}: not for a user page: {m}" for m in sorted(set(BANNED.findall(text)))]
    if not label.startswith("docs/pages/") and "\n## Release notes" not in text:
        out.append(f"{label}: missing: ## Release notes")
    if LANGUAGES_LINE not in text.splitlines():
        out.append(f"{label}: missing: canonical Languages line")
    language_page = any(label in names for names in FOLDERS.values())
    if language_page and PREPARATION not in text.splitlines():
        if not re.search(r"^## .*?(?:functions|calls|call)\b", text, re.IGNORECASE | re.MULTILINE):
            out.append(f"{label}: missing: functions section")
        if "```" not in text:
            out.append(f"{label}: missing: example")
        if not re.search(r"`[^`\n]*\([^`\n]*\)[^`\n]*`", text):
            out.append(f"{label}: missing: function text")
    return out


def main() -> None:
    """Check the needed pages and the page of each language folder."""
    pages = list(NEEDED)
    out = []
    for folder, names in FOLDERS.items():
        if (ROOT / folder).is_dir():
            here = [name for name in names if (ROOT / name).is_file()]
            pages += here[:1]
            if not here:
                out.append(f"{names[0]}: missing: the page of {folder}/")
    pages = list(dict.fromkeys(pages))
    for name in pages:
        path = ROOT / name
        if path.is_file():
            out += faults(name, path.read_text(encoding="utf-8"))
        else:
            out.append(f"{name}: missing")
    if out:
        sys.exit("\n".join(out))
    print(f"user pages: ok, {len(pages)} pages")


def self_test() -> None:
    """Check that preparation exempts content only until its mark is removed."""
    page = (
        f"# Package\n{LANGUAGES_LINE}\n{PREPARATION}\n## Release notes\nNo release yet.\n"
        f"justanyone.com LICENSE-MIT LICENSE-APACHE\n{MARK}"
    )
    for label in ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"):
        assert not faults(label, page), label
        full = page.replace(PREPARATION, "")
        for part in ("functions section", "example", "function text"):
            assert f"{label}: missing: {part}" in faults(label, full), (label, part)
        complete = full + "\n## Functions\n`example(input)`\n```text\nexample\n```\n"
        assert not faults(label, complete), label
        for part in (LANGUAGES_LINE, MARK, "justanyone.com", "LICENSE-MIT",
                     "LICENSE-APACHE", "## Release notes"):
            assert faults(label, page.replace(part, "")), (label, part)
        assert faults(label, page + "\nPLAN.md"), label
        assert faults(label, page.replace(LANGUAGES_LINE, "**Languages:** old")), label
        assert faults(label, full + "\ntext " + PREPARATION), label
    print("user pages self-test: ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif sys.argv[1:]:
        sys.exit("usage: check_pages.py [--self-test]")
    else:
        main()
