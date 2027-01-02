"""Write tests/data/plasma.tsv (run: python3 -I tools/oracle/plasma.py; needs mpmath).

Written from the equations of the task text only; it shares no code with the crate. The constants are read from
spec/constants.tsv and spec/settings.tsv. Each row is name, comma list of inputs, value, comma list of partial
derivatives (mpmath numerical differentiation at 50 digits of the equation itself). Rows that start with
"setting_" give the partial derivatives with respect to the settings in the order eps0, m_e, e, k, h, c.
The last rows are single checks with a name and a value.
"""
from pathlib import Path

import mpmath
from mpmath import mp, mpf

ROOT = Path(__file__).resolve().parent.parent.parent


def constants() -> dict:
    out = {}
    for line in (ROOT / "spec/constants.tsv").read_text().splitlines()[1:]:
        c = line.split("\t")
        out[c[1]] = mpf(c[2])
    for line in (ROOT / "spec/settings.tsv").read_text().splitlines()[1:]:
        c = line.split("\t")
        if c[0] == "vacuum_permittivity":
            out["eps0"] = mpf(c[2])
    return out


def text(x) -> str:
    return str(mpmath.nstr(x, 25, min_fixed=1, max_fixed=0))


def row(*cols: str) -> str:
    return "\t".join(cols)



def saha_x(T, p, chi_ev, g, s):
    _, me, e, k, h, _ = s
    S = 2 * g * (2 * mp.pi * me * k * T / h**2) ** mpf("1.5") * mp.exp(-chi_ev * e / (k * T))
    A = S * k * T / p
    return mp.sqrt(A / (1 + A))


def dens(T, p, chi_ev, g, s):
    x = saha_x(T, p, chi_ev, g, s)
    return x / (1 + x) * p / (s[3] * T)


def fp(n, s):
    return mp.sqrt(n * s[2] ** 2 / (s[0] * s[1])) / (2 * mp.pi)


def crit(f, s):
    return s[0] * s[1] * (2 * mp.pi * f) ** 2 / s[2] ** 2


def debye(T, n, s):
    return mp.sqrt(s[0] * s[3] * T / (n * s[2] ** 2))


def eps(n, f, nu, s):
    w = 2 * mp.pi * f
    wp2 = n * s[2] ** 2 / (s[0] * s[1])
    d = w**2 + nu**2
    return mpmath.mpc(1 - wp2 / d, -(nu / w) * wp2 / d)


def n_re(n, f, nu, s):
    return mp.re(mp.sqrt(eps(n, f, nu, s)))


def n_im(n, f, nu, s):
    return mp.im(mp.sqrt(eps(n, f, nu, s)))


def att(n, f, nu, s):
    return 20 * mp.log10(mp.e) * (2 * mp.pi * f / s[5]) * abs(n_im(n, f, nu, s))


def layer(n, f, nu, th, s):
    return att(n, f, nu, s) * th


FUNCS = {
    "ionization_fraction": (saha_x, 4),
    "electron_density": (dens, 4),
    "plasma_frequency": (fp, 1),
    "critical_electron_density": (crit, 1),
    "debye_length": (debye, 2),
    "plasma_refractive_index_re": (n_re, 3),
    "plasma_refractive_index_im": (n_im, 3),
    "plasma_attenuation_db_per_m": (att, 3),
    "layer_attenuation_db": (layer, 4),
}
ION = [(8000, 10000, "14.534", "2.25"), (12000, 101325, "14.534", "2.25"), (3000, 50000, "13.6", "1"),
       (500, 100000, "14.534", "2.25")]
IDX = [("1e17", "2.2875e9", "1e9"), ("1e16", "2.2875e9", "3e8"),
       ("2e18", "1.57542e9", "5e9"), ("1e15", "1.57542e9", "1e7")]
CASES = {
    "ionization_fraction": ION,
    "electron_density": ION,
    "plasma_frequency": [("1e18",), ("1e12",), ("3e19",)],
    "critical_electron_density": [("1575.42e6",), ("2.2875e9",)],
    "debye_length": [(6000, "1e18"), (9000, "2e20")],
    "plasma_refractive_index_re": IDX,
    "plasma_refractive_index_im": IDX,
    "plasma_attenuation_db_per_m": IDX[:3],
    "layer_attenuation_db": [("1e17", "2.2875e9", "1e9", "0.1"), ("2e18", "1.57542e9", "5e9", "0.02")],
}
# single checks: name, function, inputs
CHECKS = [
    ("check_plasma_frequency_1e18", "plasma_frequency", ("1e18",)),
    ("check_critical_density_gps_l1", "critical_electron_density", ("1575.42e6",)),
    ("check_debye_6000_1e18", "debye_length", (6000, "1e18")),
    ("check_ionization_8000", "ionization_fraction", (8000, 10000, "14.534", "2.25")),
    ("check_density_8000", "electron_density", (8000, 10000, "14.534", "2.25")),
    # a low temperature: x is small and not 0 (logarithm form of the same equation)
    ("check_ionization_300K", "ionization_fraction", (300, 101325, "14.534", "2.25")),
]


def setting_grads(f, args, s0):
    """Partial derivatives with respect to the six settings, in the order eps0, m_e, e, k, h, c."""
    out = []
    for j in range(6):
        def fj(x, j=j):
            s = list(s0)
            s[j] = x
            return f(*args, s)
        out.append(mp.diff(fj, s0[j]))
    return out


def reference(name):
    """Return the equation of a function with the settings of the spec tables, for the random check."""
    function = FUNCS[name][0]
    s0 = [constants()[n] for n in ("eps0", "electron_mass", "elementary_charge", "boltzmann_constant",
                                   "planck_constant", "speed_of_light")]
    return lambda *args: function(*args, s0)


def case_rows(name, case, s0):
    f, n = FUNCS[name]
    args = [mpf(a) for a in case]
    val = f(*args, s0)

    def g(*a):
        return f(*a, s0)

    grads = [mp.diff(g, tuple(args), tuple(int(i == j) for j in range(n))) for i in range(n)]
    sg = setting_grads(f, args, s0)
    ins = ",".join(text(a) for a in args)
    return [row(name, ins, text(val), ",".join(text(x) for x in grads)),
            row("setting_" + name, ins, text(val), ",".join(text(x) for x in sg))]


def main() -> None:
    with mp.workdps(50):
        K = constants()
        s0 = [K[n] for n in ("eps0", "electron_mass", "elementary_charge", "boltzmann_constant",
                             "planck_constant", "speed_of_light")]
        lines = []
        for name, cs in CASES.items():
            for case in cs:
                lines.extend(case_rows(name, case, s0))
        for label, name, case in CHECKS:
            args = [mpf(a) for a in case]
            lines.append(row(label, "", text(FUNCS[name][0](*args, s0)), ""))
        Path(ROOT / "tests/data/plasma.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
