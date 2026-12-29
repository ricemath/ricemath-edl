# Stagnation heating (Rust): expansion note

## New signatures (`src/heating.rs`)

- `convective_heat_flux(density, speed, nose_radius, &ConvectiveSet)`, `convective_heat_flux_enthalpy(stagnation_pressure, nose_radius, stagnation_enthalpy, wall_enthalpy, &ConvectiveSet)`; each with `_u(&set, ...)` and `_propagate(&set, values, std_devs, correlation)`. The set takes the place of `settings`, so there is no `_with` form (`spec/uncertainty.md` section 2).
- `mixture_coefficient(&[(ConvectiveSet, mass_fraction)]) -> Measured<f64>`; `ConvectiveSet::enthalpy`, `ConvectiveSet::k`, `by_key`.
- `fay_riddell_heat_flux(...)` (ten arguments), `fay_riddell_heat_flux_with(&FayRiddellSet, ...)`, `_u`, `_propagate`; `newtonian_velocity_gradient(nose_radius, p_e, p_inf, rho_e)` with `_u` and `_propagate`.
- `radiative_heat_flux_venus(density, speed, nose_radius)`, `_with(&VenusSet, ...)`, `_u`, `_propagate`.
- `radiative_equilibrium_temperature(heat_flux, emissivity)`, `_with(&Settings, ...)`, `_u(&Settings, ...)`, `_propagate`.
- `ablated_mass_per_area`, `recession_depth`, `shock_standoff_ratio`: plain, `_u`, `_propagate`; no setting.
- Sets: `SUTTON_GRAVES_MARS`, `TR_R376_{N2,O2,H2,HE,NE,AR,CO2,NH3,CH4,AIR}`, `FAY_RIDDELL_1958`, `VENUS_RADIATIVE`; lines in `spec/calibrations/shipped.tsv` (39 lines). `Settings` has no new field, so the parser and `spec/settings.tsv` are unchanged: no setting is named by the task text that is not a set argument.

## Measured accuracy

- Values equal the 50-digit generator `tools/oracle/heating.py` to 1e-9 (relative); each derivative of a `_propagate` form to 1e-9 (`tests/heating.rs`, fixtures `tests/data/heating.tsv`).
- 1e6 W/m^2 and emissivity 0.85 give 2134.235475 K. With Le = 1 the bracket is 1 (the result does not depend on `h_dissociation`). The slopes of the convective flux are 1/2 (density), -1/2 (nose radius) and 3 (speed). The air form with the speed and the enthalpy form agree to 1e-12 for `h_w = 0`.
- A Monte Carlo check with a fixed seed (3 functions, one with correlated inputs) agrees with the propagated standard deviation to 3 % (5 % for the recession depth).
- The two Venus parts have a step of about 0.02 % at 10028 m/s (the ratio of the upper to the lower part is 1.00022). Near the seam the `_propagate` form gives the side with the larger standard deviation and `near_limit` when the step is at most 1 % of that standard deviation, else `Unavailable`.
- NASA TR R-376 Eq. (44) with the Table II coefficients of CO2 and N2 and mass fractions 0.5 and 0.5 gives K = 0.11579. The report's Table III prints its own check values for other base coefficients; these were used by hand for 0.8655 N2 + 0.1345 CO2 and 0.3889 N2 + 0.6111 CO2 and agree to the printed digits.

## Left out, and open

- The relation of Tauber and Sutton for Earth and Mars (Eq. 3 of NTRS 20200002354 is a different Mars relation): its table is not printed in a document of the list. Open; no function.
- Sets for Venus, Titan and the giant planets from TR R-376: the mass fractions of these atmospheres are not in the documents that were read (the report gives K for the base gases and some mixtures only). `mixture_coefficient` gives the rule; the caller supplies the fractions. Open.
- `shock_standoff_ratio`: the coefficients `a` and `b` of Billig 1967 were not found in an open document of the list; they are arguments with no default, and no number was written from memory. Open.
- Reading of the record `sutton_graves_mars`: the unit of `k` is W/m^2 in SI inputs. The report's air coefficient gives `k` = 1.748e-4 W/m^2 with the same form, the same order of size as 1.83e-4. This is a consistency check, not a statement in the source.
- Record and reading of all shipped numbers are equal: 0.76 and the exponents, 1.83e-4, 8.497e-63 with 18, 2.195e-22 with 7.9, exponents 1.2 and 0.49. Table II values were read in the page image and the text layer; both agree.
- The set coefficients of the Venus relation hold `seam_speed`, `max_speed` and the nose radius limits as plain numbers; their standard deviation is 0. The stagnation pressure limit (1 to 10 atm) cannot be checked, because no function takes the pressure.
- The standard deviations of the coefficients of the sets are 0 for every shipped set; the code adds their parts when a caller sets them (tested for `k` and one exponent of the Fay and Riddell relation).
- No `_budget` form: the sources give no scatter in dex.
- The step from `K` to `k` is an approximation: it uses `p_s = rho V^2`, the Newtonian limit, and `h_s = V^2/2`.
