"""Write tests/data/heating.tsv (run: python3 -I tools/oracle/heating.py; needs mpmath).

Written from the equations of the task text only; it shares no code with the crate. Each row is
name, comma list of inputs, value, comma list of partial derivatives (mpmath numerical differentiation at
50 digits of the equation itself). The last rows are single checks with a name and a value.
"""
import operator
from pathlib import Path

import mpmath
from mpmath import mp, mpf

ATM = mpf(101325)


def sigma_exact():
    k, h, c = mpf("1.380649e-23"), mpf("6.62607015e-34"), mpf(299792458)
    return 2 * mp.pi**5 * k**4 / (15 * h**3 * c**2)


def venus(rho, v, r, high):
    a, b = (mpf("8.497e-63"), 18) if high else (mpf("2.195e-22"), mpf("7.9"))
    return a * v**b * rho ** mpf("1.2") * r ** mpf("0.49")


def venus_flux(rho, v, r):
    """Return the two-part Venus relation: the upper part is used from 10028 m/s."""
    return venus(rho, v, r, v >= 10028)


FUNCS = {
    "convective_mars": lambda rho, v, r: mpf("1.83e-4") * mp.sqrt(rho / r) * v**3,
    "convective_air": lambda rho, v, r: mpf("0.1113") / (2 * mp.sqrt(ATM)) * mp.sqrt(rho / r) * v**3,
    "convective_enthalpy_air": lambda ps, r, hs, hw: mpf("0.1113") * mp.sqrt(ps / ATM / r) * (hs - hw),
    "newtonian_velocity_gradient": lambda r, pe, pinf, rho: mp.sqrt(2 * (pe - pinf) / rho) / r,
    "fay_riddell": lambda re, me, rw, mw, he, hw, hd, pr, le, du: (
        mpf("0.76") * pr ** mpf("-0.6") * (rw * mw) ** mpf("0.1") * (re * me) ** mpf("0.4")
        * (1 + (le ** mpf("0.52") - 1) * hd / he) * (he - hw) * mp.sqrt(du)),
    "venus": venus_flux,
    "venus_high": lambda rho, v, r: venus(rho, v, r, True),
    "venus_low": lambda rho, v, r: venus(rho, v, r, False),
    "radiative_equilibrium_temperature": lambda q, e: (q / (e * sigma_exact())) ** (mpf(1) / 4),
    "ablated_mass_per_area": operator.truediv,
    "recession_depth": lambda q, qs, rho: q / (qs * rho),
    "shock_standoff_ratio": lambda m, a, b: a * mp.exp(b / m**2),
}

CASES = {
    "convective_mars": [(1e-4, 5000, 1.0), (2.5e-3, 6500, 0.35)],
    "convective_air": [(1e-4, 7500, 0.5), (3e-3, 11000, 1.2)],
    "convective_enthalpy_air": [(2.0e5, 0.5, 2.5e7, 1.0e6), (1.0e4, 1.5, 6.0e7, 0.0)],
    "newtonian_velocity_gradient": [(0.5, 1.0e5, 0.0, 0.5), (1.2, 4.0e4, 500, 0.02)],
    "fay_riddell": [(0.01, 1e-4, 1.0, 1e-4, 2.0e7, 1.0e6, 1.0e7, 0.71, 1.4, 5000),
                    (0.02, 2e-4, 0.8, 1.5e-4, 3.0e7, 2.0e6, 0.0, 0.7, 1.0, 3000)],
    "venus_high": [(2.0e-3, 11000, 0.5), (1.0e-3, 10028, 0.3)],
    "venus_low": [(1.0e-3, 9000, 0.3), (5.0e-3, 7500, 0.7)],
    "radiative_equilibrium_temperature": [(1.0e6, 0.85), (2.5e7, 0.6)],
    "ablated_mass_per_area": [(3.0e7, 1.0e7), (1.2e8, 2.5e6)],
    "recession_depth": [(3.0e7, 1.0e7, 1500), (1.2e8, 2.5e6, 280)],
    "shock_standoff_ratio": [(2.0, 0.5, 0.3), (10.0, 0.7, -1.2)],
}


def text(x) -> str:
    return str(mpmath.nstr(x, 25, min_fixed=1, max_fixed=0))


def row(*cols: str) -> str:
    return "\t".join(cols)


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
        f = FUNCS["radiative_equilibrium_temperature"]
        # with Le = 1 the bracket of b is 1 (the equation itself)
        lines.extend((
            row("check_temperature_1e6_0.85", "", text(f(mpf(10) ** 6, mpf("0.85"))), ""),
            row("check_bracket_le_1", "", text(1 + (mpf(1) ** mpf("0.52") - 1) * mpf(3) / 7), ""),
        ))
        # k from K for 1 atm: p_s = rho V^2, h_s = V^2 / 2, h_w = 0; both forms agree
        rho, v, r = mpf("0.002"), mpf(9000), mpf("0.8")
        direct = FUNCS["convective_air"](rho, v, r)
        enth = FUNCS["convective_enthalpy_air"](rho * v**2, r, v**2 / 2, mpf(0))
        lines.append(row("check_air_forms_equal", "", text(direct / enth), ""))
        # the step of the two Venus parts at 10028 m/s (high / low)
        a = FUNCS["venus_high"](mpf("0.001"), mpf(10028), mpf("0.3"))
        b = FUNCS["venus_low"](mpf("0.001"), mpf(10028), mpf("0.3"))
        lines.append(row("check_venus_step_ratio", "", text(a / b), ""))
        # TR R-376 Eq. 44 with equal Prandtl numbers: 1/K^2 = sum c_i / K_i^2 for 0.5 CO2 + 0.5 N2
        k = 1 / mp.sqrt(mpf("0.5") / mpf("0.1210") ** 2 + mpf("0.5") / mpf("0.1112") ** 2)
        lines.append(row("check_mixture_co2_n2", "", text(k), ""))
        Path("tests/data/heating.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
