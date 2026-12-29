# Calibration sets

The Ada library has the shipped heating sets (convective, Fay and Riddell, Venus), chosen by key; it has no user-built set yet (see `ada/README.md`). Its module `entry` needs no set.

The module `heating` ships the sets below. A calibration set of this module is an argument of a function and has no field in `Settings`. Each coefficient has a line in `spec/calibrations/shipped.tsv`. No source gives a scatter in dex, so `scatter` is 0 and a budget would have no scatter term.

| Key | Paper | Sample and valid range |
|---|---|---|
| `sutton_graves_mars` | Sutton and Graves 1971 as stated in NASA NTRS 20200002354, Eq. (2): `k = 1.83e-4` | 97 % CO2 and 3 % N2; no range stated. The unit of `q` is W/m^2: the general form of NASA TR R-376 with `K` of the CO2 rows gives the same order of size |
| `tr_r376_n2`, `_o2`, `_h2`, `_he`, `_ne`, `_ar`, `_co2`, `_nh3`, `_ch4`, `tr_r376_air` | Sutton and Graves 1971, NASA TR R-376, Table II: `K` in kg s^-1 m^-3/2 atm^-1/2 | computer results for equilibrium gas, stagnation pressure 0.001 to 100 atm (stated in the report), cold wall; `air` is 0.2320 O2 and 0.7680 N2 by mass. `k = K/(2 sqrt(101325))` is derived, and the step is an approximation |
| `fay_riddell_1958` | Fay and Riddell 1958 as stated in NASA NTRS 20200002354, Eq. (1): constant 0.76 and exponents -0.6, 0.1, 0.4, 0.52 | no range stated in the source; one set |
| `venus_radiative` | NASA NTRS 20120001655, Eq. (2a) and (2b) | 96.5 % CO2 and 3.5 % N2; 10028 to 12000 m/s (`a = 8.497e-63`, `b = 18`) and below 10028 m/s (`a = 2.195e-22`, `b = 7.9`); density exponent 1.2, radius exponent 0.49; stagnation pressure 1 to 10 atm and nose radius 0.20 to 0.75 m |

The default of `convective_heat_flux` is a choice of the caller: there is none, the set is an argument. To make a coefficient exact, copy the set and set its standard deviation to 0. Mixtures of base gases: `mixture_coefficient` (Eq. 44 of TR R-376). The mass fractions of the atmospheres of Venus, Titan and the giant planets were not read, so the library has no set for them.

The rule: a calibration set holds the fitted coefficients of one relation from one paper, with a key and a citation. A set is shipped only when its source was read and the numbers equal the record of the planner. When two papers give different numbers for one relation, both are named sets and the documentation says which paper each one follows.

The module `entry` ships no calibration set: its three source reports are named as methods, and no fitted number is used.

The module `plasma` ships no calibration set: each formula is derived from its definition, and its only measured number is the setting `vacuum_permittivity` (see `docs/pages/settings.md`).

The module `parachute` ships no calibration set: each formula is derived from its definition, and the canopy numbers (fill constant, opening load factor, load reduction factor, tested limits) are arguments of the caller. No tested range of a canopy is shipped, because the three reports of the task were not read in this version.

In Excel (Office.js) a calibration set is the optional last argument `settings` of a function, for example `sutton_graves_mars` (see `excel/README.md`).

In Excel give the key of a set as the argument `calibration` of the functions that take one (see `excel-xll/README.md`).

In Java, give the key of a set with `Options.NONE.withCalibration("sutton_graves_mars")` as first argument of the call.

In C# give the key as the argument `calibration`, for example `Edl.ConvectiveHeatFlux(density, speed, noseRadius, "tr_r376_air")`.

In COBOL give the calibration key as a text (pointer and length) in the `set_key` argument; see `cobol/README.md`.

The MATLAB and GNU Octave package takes a calibration key with the option `'Calibration'`, for example `ricemath.edl.convective_heat_flux(1e-4, 5e3, 1.0, 'Calibration', 'sutton_graves_mars')`; see `matlab/README.md`.

The Perl package `Math::RiceMath::Edl` chooses a set with the option `calibration => 'key'` (see `perl/README.md`).
Fortran: give the key of a calibration set in the optional argument `calibration` of a function.

## Go

The Go library ships the heating sets (`edl.SuttonGravesMars`, `edl.TrR376Air` and the other gases, `edl.FayRiddell1958`, `edl.VenusRadiative`) with the values of this page; its settings hold the named set of constants `codata2022_iau2015`.
