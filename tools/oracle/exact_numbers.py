"""Write tests/fixtures/exact_numbers.tsv (run: python3 -I tools/oracle/exact_numbers.py; needs mpmath)."""
import struct
from fractions import Fraction
from pathlib import Path

import mpmath

FRACTIONS = [
    ("third", 1, 3), ("two_thirds", 2, 3), ("minus_fifth", -1, 5), ("tenth", 1, 10),
    ("four_405", 4, 405), ("743_336", 743, 336), ("46_25515", 46, 25515),
    ("two_53", 9007199254740992, 1), ("inverse_two_53", 1, 9007199254740992),
    ("almost_one", 9007199254740991, 9007199254740992),
    ("large_a", 9007199254740881, 9007199254740991), ("large_b", -9007199254740847, 4503599627370449),
    ("large_c", 6004799503160661, 9007199254740993 - 2), ("large_d", 1, 9007199254740987),
]


def bits(value: float) -> str:
    return struct.pack(">d", value).hex()


def constants():
    """The two constants of spec/constants.tsv that are computed from definitions (exact inputs of that file)."""
    with mpmath.workdps(60):
        h, k, c = mpmath.mpf(662607015) / 10**42, mpmath.mpf(1380649) / 10**29, mpmath.mpf(299792458)
        au = mpmath.mpf(149597870700)
        sigma = 2 * mpmath.pi**5 * k**4 / (15 * h**3 * c**2)
        parsec = mpmath.mpf(648000) / mpmath.pi * au
    return [("stefan_boltzmann_constant", sigma), ("parsec", parsec)]


def main() -> None:
    lines = ["id\tnumerator\tdenominator\tbits\tnote"]
    for name, p, q in FRACTIONS:
        lines.append(f"{name}\t{p}\t{q}\t{bits(float(Fraction(p, q)))}\tfraction")
    for name, value in constants():
        lines.append(f"{name}\t-\t-\t{bits(float(value))}\t{mpmath.nstr(value, 60)}")
    out = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "exact_numbers.tsv"
    out.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
