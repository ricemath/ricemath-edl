"""Stop the gate on a decimal literal in src/ that is not exact (spec/exact.md section 2).

Python standard library only. Run with `python3 -I tools/check_exact_numbers.py`;
`--self-test` runs the built-in cases.
"""
import re
import sys
from fractions import Fraction
from pathlib import Path

SOURCES = ("spec/constants.tsv", "spec/settings.tsv", "spec/calibrations/shipped.tsv")
IDENT = re.compile(r"[A-Za-z_0-9]")


RAW_STRING = re.compile(r'b?r(#*)"')
CHAR_LIT = re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'\n])'")
LIFETIME = re.compile(r"'[A-Za-z_]\w*")


def _block_comment_end(text: str, i: int) -> int:
    depth, j = 1, i + 2
    while depth and j < len(text):
        pair = text[j:j + 2]
        if pair == "/*":
            depth, j = depth + 1, j + 2
        elif pair == "*/":
            depth, j = depth - 1, j + 2
        else:
            j += 1
    return j


def _string_end(text: str, i: int) -> int:
    j = i + (2 if text[i] == "b" else 1)
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    return j + 1


def _quote_end(text: str, i: int) -> int:
    m = CHAR_LIT.match(text, i) or LIFETIME.match(text, i)
    return m.end() if m else i + 1


def _skip_end(text: str, i: int):
    """End offset of the comment, string, char or lifetime that starts at i, or None."""
    n = len(text)
    two = text[i:i + 2]
    raw = RAW_STRING.match(text, i)
    if two == "//":
        j = text.find("\n", i)
        return n if j < 0 else j
    if two == "/*":
        return _block_comment_end(text, i)
    if raw and (i == 0 or not IDENT.match(text[i - 1])):
        end = text.find('"' + raw.group(1), raw.end())
        return n if end < 0 else end + 1 + len(raw.group(1))
    if text[i] == '"' or two == 'b"':
        return _string_end(text, i)
    if text[i] == "'":
        return _quote_end(text, i)
    return None


def mask(text: str) -> str:
    """Rust source with comments, strings, character literals and lifetimes as spaces (newlines stay)."""
    out, i = [], 0
    while i < len(text):
        j = _skip_end(text, i)
        if j is None:
            out.append(text[i])
            i += 1
        else:
            out.append("".join(c if c == "\n" else " " for c in text[i:j]))
            i = j
    return "".join(out)


NUMBER_TAIL = re.compile(r"(?P<frac>\.(?![.A-Za-z_])[0-9_]*)?(?P<exp>[eE][+-]?[0-9_]*[0-9][0-9_]*)?(?P<suffix>[A-Za-z][A-Za-z0-9_]*)?")


def literals(code: str):
    """Yield (offset, token, text) for each decimal literal of masked code; text is the plain number."""
    i, n = 0, len(code)
    while i < n:
        if not code[i].isdigit() or (i and (IDENT.match(code[i - 1]) or (code[i - 1] == "." and code[i - 2:i] != ".."))):
            i += 1
            continue
        if code[i] == "0" and code[i + 1:i + 2] in ("x", "o", "b"):
            j = i + 2
            while j < n and IDENT.match(code[j]):
                j += 1
            i = j
            continue
        j = i
        while j < n and (code[j].isdigit() or code[j] == "_"):
            j += 1
        m = NUMBER_TAIL.match(code, j)
        assert m is not None  # every group is optional
        end = m.end()
        frac, exp, suffix = m.group("frac"), m.group("exp"), m.group("suffix") or ""
        suffix_ok = not (exp is None and suffix[:1] in ("e", "E"))
        if suffix_ok and (frac is not None or exp is not None or suffix in ("f32", "f64")):
            plain = code[i:j].replace("_", "")
            if frac is not None:
                plain += "." + (frac[1:].replace("_", "") or "0")
            if exp is not None:
                plain += exp.replace("_", "")
            yield i, code[i:end], plain
        i = max(end, i + 1)


def cell_value(cell: str):
    cell = cell.strip()
    if re.fullmatch(r"[+-]?[0-9]+/[0-9]+", cell):
        p, q = cell.split("/")
        return int(p) / int(q) if int(q) else None
    try:
        return float(cell)
    except ValueError:
        return None


def source_numbers(root: Path = Path()) -> set:
    values = set()
    for name in SOURCES:
        path = root / name
        if not path.is_file():
            continue
        for line in path.read_text().splitlines():
            if line.startswith("#"):
                continue
            for cell in line.split("\t"):
                v = cell_value(cell)
                if v is not None:
                    values.add(v)
    return values


def exact_in_binary(plain: str) -> bool:
    try:
        return Fraction(plain) == Fraction(float(plain))
    except (OverflowError, ValueError):
        return False


def is_power_of_ten(plain: str) -> bool:
    value = Fraction(plain)
    if value < 1 or value.denominator != 1:
        return False
    k = len(str(value.numerator)) - 1
    return value == 10 ** k


def check_text(name: str, text: str, numbers: set):
    """The list of messages for one file."""
    errors = []
    lines = text.splitlines()
    cut = next((k for k, l in enumerate(lines) if l.strip() == "#[cfg(test)]"), len(lines))
    text = "\n".join(lines[:cut]) + "\n"
    lines = lines[:cut]
    code = mask(text)
    starts = [0]
    for m in re.finditer("\n", text):
        starts.append(m.end())
    import bisect
    region, regions = False, set()
    for k, l in enumerate(lines, 1):
        s = l.strip()
        if s.startswith("// exact-ok-begin:"):
            region = True
        elif s.startswith("// exact-ok-end"):
            region = False
        elif region:
            regions.add(k)
    for off, token, plain in literals(code):
        line = bisect.bisect_right(starts, off)
        raw = lines[line - 1] if line <= len(lines) else ""
        if exact_in_binary(plain) or is_power_of_ten(plain):
            continue
        if float(plain) in numbers or line in regions or re.search(r"//\s*exact-ok:\s*\S", raw):
            continue
        errors.append(f"{name}:{line}: decimal literal {token} is not exact; use exact::ratio or a number of a source (spec/exact.md)")
    return errors


def self_test() -> None:
    numbers = {6.6743e-11, 2 / 3, 0.1 + 0.2}
    cases_pass = [
        "let a = 2.0;", "let a = 0.5;", "let a = 1e3;", "let a = 1e44;", "let a = 1_000.5;", "let a = 3f64;",
        "let a = 6.67430e-11;", "let a = 0.6666666666666666;", "let a = 7; let b = 0x1f; let c = 0o7; let d = 0b11;",
        "let a = pair.0;", "for i in 1..2 {}", "let a = 1.max(2);", "// 0.1\nlet a = 1;", "let s = \"0.1\";",
        "let c = '0'; let l: &'a str = x;", "let a = 0.1; // exact-ok: tolerance of the loop",
        "// exact-ok-begin: tools/oracle/x.py\nlet a = [0.1, 0.3];\n// exact-ok-end\n",
        "let a = 0.5;\n#[cfg(test)]\nmod t { fn f() { let a = 0.3; } }\n", "let a = 1.5f64; let b = 0.125;",
    ]
    cases_fail = [
        ("let a = 0.3333333333333333;", "0.3333333333333333"), ("let a = 0.1;", "0.1"), ("let a = 2.5e-3;", "2.5e-3"),
        ("let a = 1e-7;", "1e-7"), ("let a = 1.1f64;", "1.1f64"), ("let a = 1_000.1;", "1_000.1"), ("let a = 0.1_f32;", "0.1_f32"),
        ("let a = 0..1.1;", "1.1"), ("let a = 0.1; // not a mark", "0.1"),
        ("// exact-ok-begin: x\nlet a = 0.1;\n// exact-ok-end\nlet b = 0.3;", "0.3"),
        ("fn f() {}\n#[cfg(test)]\nlet a = 1;\nlet b = 0.1;\n", None),
    ]
    for src in cases_pass:
        found = check_text("t.rs", src, numbers)
        assert not found, (src, found)
    for src, lit in cases_fail:
        found = check_text("t.rs", src, numbers)
        if lit is None:
            assert not found, (src, found)  # the test part is not read
            continue
        assert len(found) == 1 and found[0].startswith("t.rs:") and f"literal {lit} " in found[0], (src, found)
    where = check_text("src/a.rs", "fn f() {\n    let a = 0.3333333333333333;\n}\n", numbers)
    assert where and where[0].startswith("src/a.rs:2:") and "0.3333333333333333" in where[0], where
    tokens = {
        "1.0": "1.0", "2.5e3": "2.5e3", "1_000.5": "1000.5", "3f64": "3", "1e3": "1e3", "1.": "1.0",
    }
    for src, plain in tokens.items():
        got = [p for _, _, p in literals(mask(f"let a = {src};"))]
        assert got == [plain], (src, got)
    for src in ("1", "0xff", "0b1", "0o7", "pair.0", "1u8", "1_000", "1.max(2)", "x.0.1"):
        got = [t for _, t, _ in literals(mask(f"let a = {src};"))]
        assert not got, (src, got)
    assert [t for _, t, _ in literals(mask("let a = 1..2;"))] == []
    assert cell_value("2/3") == 2 / 3 and cell_value("1e-3") == 1e-3 and cell_value("a/b") is cell_value("-") is None
    print("check_exact_numbers: self-test ok")


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    numbers = source_numbers()
    errors = []
    for path in sorted(Path("src").rglob("*.rs")):
        errors += check_text(str(path), path.read_text(), numbers)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
