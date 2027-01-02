"""Write tests/data/entry_dynamics.tsv (run: python3 -I tools/oracle/entry_dynamics.py; needs mpmath).

Written from the equations of the task text only; it shares no code with the crate. Each row is
name, comma list of inputs, value, comma list of partial derivatives (mpmath numerical differentiation at
50 digits of the equation itself). The last rows are single checks with a name and a value.
"""
from pathlib import Path

import mpmath
from mpmath import mp, mpf

FUNCS = {
    "ballistic_coefficient": lambda m, cd, a: m / (cd * a),
    "ballistic_entry_speed": lambda ve, g, rho, h, b: ve * mp.exp(rho * h / (2 * b * mp.sin(g))),
    "ballistic_peak_deceleration": lambda ve, g, h: -ve**2 * mp.sin(g) / (2 * mp.e * h),
    "ballistic_peak_density": lambda b, g, h: -b * mp.sin(g) / h,
    "ballistic_peak_speed": lambda ve: ve * mp.exp(-mpf(1) / 2),
    "glide_speed": lambda r, g, rho, b, ld, s: mp.sqrt(g * r / (1 + rho * r * ld * mp.cos(s) / (2 * b))),
    "glide_range": lambda r, g, v, ld: (r / 2) * ld * mp.log(1 / (1 - v**2 / (g * r))),
}

def text(x) -> str:
    return str(mpmath.nstr(x, 25, min_fixed=1, max_fixed=0))


def row(*cols: str) -> str:
    return "\t".join(cols)


def main() -> None:
  with mp.workdps(50):
      DEG = mp.pi / 180
      CASES = {
          "ballistic_coefficient": [(1000, 1.2, 3.5), (45.5, 0.8, 0.02)],
          "ballistic_entry_speed": [(11000, -6.5 * DEG, 0.01, 7200, 300), (7800, -1.5, 1e-4, 8000, 120),
                                    (11000, -0.3, 0, 7200, 300)],
          "ballistic_peak_deceleration": [(11000, -6.5 * DEG, 7200), (7800, -1.5, 8500)],
          "ballistic_peak_density": [(300, -6.5 * DEG, 7200), (50, -1.2, 11000)],
          "ballistic_peak_speed": [(11000,), (7800,)],
          "glide_speed": [(6471000, 9.5, 1e-4, 300, 1.2, 0.3), (6471000, 9.5, 0, 300, 1.2, 0), (3.5e6, 3.7, 2e-3, 80, 0.4, -1.1)],
          "glide_range": [(6471000, 9.5, 6000, 1.2), (3.5e6, 3.7, 2000, 0.4)],
      }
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
      # single checks
      g0 = mpf("9.80665")
      peak = FUNCS["ballistic_peak_deceleration"](mpf(11000), -mpf("6.5") * DEG, mpf(7200)) / g0
      lines.extend((row("check_peak_g_11000_6.5deg_7200", "", text(peak), ""),
                    row("check_speed_ratio_at_peak", "", text(mp.exp(-mpf(1) / 2)), "")))
      # maximum over density of rho V(rho)^2 / (2 beta), found with the equation (beta = 300)
      ve, ga, h, b = mpf(11000), -mpf("6.5") * DEG, mpf(7200), mpf(300)
      dec = lambda rho: rho * (ve * mp.exp(rho * h / (2 * b * mp.sin(ga)))) ** 2 / (2 * b)
      rho_star = mp.findroot(lambda r: mp.diff(dec, r), (mpf('0.001'), mpf('0.05')), solver='illinois', tol=mpf(10) ** -30)
      lines.append(row("check_max_over_density_g", "", text(dec(rho_star) / g0), ""))
      Path("tests/data/entry_dynamics.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
