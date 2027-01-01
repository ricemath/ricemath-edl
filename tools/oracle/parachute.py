"""Write tests/data/parachute.tsv (run: python3 -I tools/oracle/parachute.py; needs mpmath).

Written from the equations of the task text only; it shares no code with the crate. Each row is
name, comma list of inputs, value, comma list of partial derivatives (mpmath differentiation at 50 digits of
the equation itself). Rows that start with check_ are single checks with a name and a value. The drift rows
(drift_cov) hold the heights, rates, winds, wind sd and rate sd as semicolon lists and the covariance and time.
"""
from pathlib import Path

import mpmath
from mpmath import mp, mpf

G0 = mpf("9.80665")
FUNCS = {
    "descent_rate": lambda m, g, rho, a: mp.sqrt(2 * m * g / (rho * a)),
    "drag_area_for_rate": lambda m, g, rho, v: 2 * m * g / (rho * v**2),
    "canopy_diameter": lambda a, cd: mp.sqrt(4 * a / (mp.pi * cd)),
    "filling_time": lambda n, d, v: n * d / v,
    "opening_load": lambda q, a, cx, x1: q * a * cx * x1,
    "opening_load_g": lambda q, a, cx, x1, m: q * a * cx * x1 / (m * G0),
}
CASES = {
    "descent_rate": [(100, "9.80665", "1.225", 40), (80, 3.71, 0.02, 120)],
    "drag_area_for_rate": [(100, "9.80665", "1.225", "6.3267007877"), (80, 3.71, 0.02, 60)],
    "canopy_diameter": [(40, "0.8"), (1200, 0.62)],
    "filling_time": [(8, 10, 40), (6.5, 19.7, 150)],
    "opening_load": [(2000, 40, "1.5", "0.5"), (720, 1200, 1.8, 0.9)],
    "opening_load_g": [(2000, 40, "1.5", "0.5", 100), (720, 1200, 1.8, 0.9, 900)],
}
# layers: heights, rates, east, north, east sd, north sd, rate sd
LAYERS = [
    ([1000, 2000, 500], [5, 6, 7], [3, -4, 10], [1, 2, -6], ["0.5", 1, 2], [1, "0.7", 1], ["0.2", "0.3", "0.1"]),
]


def text(x) -> str:
    return str(mpmath.nstr(x, 25, min_fixed=1, max_fixed=0))


def row(*cols: str) -> str:
    return "\t".join(cols)


def partial(h, num, den, wrt_num):
    """Derivative of num*h/den by mpmath differentiation, with every value passed in."""
    if wrt_num:
        return mp.diff(lambda x: x * h / den, num)
    return mp.diff(lambda x: num * h / x, den)


def main() -> None:
    with mp.workdps(50):
        lines = []
        for name, cases in CASES.items():
            f = FUNCS[name]
            for case in cases:
                args = [mpf(c) for c in case]
                grads = []
                for i in range(len(args)):
                    order = [0] * len(args)
                    order[i] = 1
                    grads.append(mp.diff(f, tuple(args), tuple(order)))
                lines.append(row(name, ",".join(text(a) for a in args), text(f(*args)), ",".join(text(g) for g in grads)))
        for h, v, u, w, su, sw, sv in LAYERS:
            h, v, u, w, su, sw, sv = ([mpf(x) for x in s] for s in (h, v, u, w, su, sw, sv))
            n = len(h)
            east = sum(u[i] * h[i] / v[i] for i in range(n))
            north = sum(w[i] * h[i] / v[i] for i in range(n))
            time = sum(h[i] / v[i] for i in range(n))
            # covariance from the partial derivatives of the equations by mpmath differentiation
            eu = [partial(h[i], u[i], v[i], True) for i in range(n)]
            ev = [partial(h[i], u[i], v[i], False) for i in range(n)]
            nw = [partial(h[i], w[i], v[i], True) for i in range(n)]
            nv = [partial(h[i], w[i], v[i], False) for i in range(n)]
            cee = sum(eu[i] ** 2 * su[i] ** 2 + ev[i] ** 2 * sv[i] ** 2 for i in range(n))
            cnn = sum(nw[i] ** 2 * sw[i] ** 2 + nv[i] ** 2 * sv[i] ** 2 for i in range(n))
            cen = sum(ev[i] * nv[i] * sv[i] ** 2 for i in range(n))
            tsd = mp.sqrt(sum((h[i] / v[i] ** 2) ** 2 * sv[i] ** 2 for i in range(n)))
            j = lambda s: ";".join(text(x) for x in s)
            lines.append(row("drift_cov", "|".join(j(s) for s in (h, v, u, w, su, sw, sv)),
                             ",".join(text(x) for x in (east, north, time, cee, cen, cnn, tsd)), ""))
        # single checks
        d = FUNCS["descent_rate"](mpf(100), G0, mpf("1.225"), mpf("0.8") * 50)
        lines.append(row("check_rate_example", "", text(d), ""))
        lines.extend((
            row("check_share_k1", "", text(1 - mp.exp(-mpf(1) / 2)), ""),
            row("check_share_k3", "", text(1 - mp.exp(-mpf(9) / 2)), ""),
        ))
        Path("tests/data/parachute.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
