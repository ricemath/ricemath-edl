# Planner records: heating

The rules for this file are in `spec/calibrations/README.md`. A record gives what the planner read.
It is not yet a value of the library: a task reads the source again before it uses a record.

### fay_riddell_1958
- quantity: laminar convective heat flux at the stagnation point of a blunt body in dissociated air
- form: q = C Pr^-0.6 (rho_w mu_w)^0.1 (rho_e mu_e)^0.4 [1 + (Le^0.52 - 1) h_D/h_e] (h_e - h_w) sqrt(du_e/dx), with du_e/dx = (1/R_n) sqrt(2 (p_e - p_inf)/rho_e)
- constants: C=0.76; exponents -0.6, 0.1, 0.4, 0.52
- units: SI
- scatter: none given
- valid: not stated in this source
- source: Fay and Riddell 1958, as stated by the authors of NASA NTRS document 20200002354 (updated stagnation point aeroheating correlations for Mars entry)
- locator: Eq. (1)
- planner_read: text

### sutton_graves_mars
- quantity: convective heat flux at the stagnation point, 97 % CO2 and 3 % N2
- form: q = k sqrt(rho/R_n) V^3
- constants: k=1.83e-4
- units: rho kg/m^3, R_n m, V m/s. The unit of q is not beside the equation; the list of symbols gives W/cm^2 for heat flux. The task finds the unit with the general form of NASA TR R-376 before it ships the set
- scatter: none given
- valid: not stated in this source
- source: Sutton and Graves 1971, as stated by NASA NTRS document 20200002354
- locator: Eq. (2)
- planner_read: text

### venus_radiative
- quantity: radiative heat flux at the stagnation point, 96.5 % CO2 and 3.5 % N2 (Venus)
- form: q = a V^b rho^1.2 R_n^0.49
- constants: for 10028 m/s to 12000 m/s a=8.497e-63, b=18; below 10028 m/s a=2.195e-22, b=7.9
- units: q W/m^2, rho kg/m^3, R_n m, V m/s
- scatter: none given
- valid: stagnation pressure 1 to 10 atm, nose radius 0.20 to 0.75 m
- source: NASA NTRS document 20120001655 (stagnation point radiative heating relations for Venus entry)
- locator: Eq. (2a) and (2b)
- planner_read: text; the superscripts are on their own lines in the text, so read each digit again
