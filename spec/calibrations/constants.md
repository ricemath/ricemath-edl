# Planner records: constants

The rules for this file are in `spec/calibrations/README.md`. A record gives what the planner read.
It is not yet a value of the library: a task reads the source again before it uses a record.

### codata2022_g
- quantity: Newtonian constant of gravitation
- form: G = constant
- constants: G=6.67430e-11 (sd 0.00015e-11); relative sd 2.2e-5; not exact
- units: m^3 kg^-1 s^-2
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.00015
- notes: The paper says (Section on comparison of 2022 and 2018) that the 2022 value of G is identical to the 2018 value; see codata2018_g.

### codata2022_c
- quantity: speed of light in vacuum
- form: c = constant
- constants: c=299792458 (exact)
- units: m s^-1
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text

### codata2022_h
- quantity: Planck constant
- form: h = constant
- constants: h=6.62607015e-34 (exact)
- units: J Hz^-1 (= J s)
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text
- notes: hbar = 1.054571817...e-34 J s (exact) is in the same table.

### codata2022_e
- quantity: elementary charge
- form: e = constant
- constants: e=1.602176634e-19 (exact)
- units: C
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text

### codata2022_k
- quantity: Boltzmann constant
- form: k = constant
- constants: k=1.380649e-23 (exact)
- units: J K^-1
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text

### codata2022_sigma_sb
- quantity: Stefan-Boltzmann constant
- form: sigma = (pi^2/60) * k^4 / (hbar^3 * c^2) = constant
- constants: sigma=5.670374419...e-8 (exact)
- units: W m^-2 K^-4
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text
- notes: Exact because it is made of exact constants; the printed decimal is truncated (...).

### codata2022_m_p
- quantity: proton mass
- form: m_p = constant
- constants: m_p=1.67262192595e-27 (sd 0.00000000052e-27); relative sd 3.1e-10; not exact
- units: kg
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.00000000052

### codata2022_m_e
- quantity: electron mass
- form: m_e = constant
- constants: m_e=9.1093837139e-31 (sd 0.0000000028e-31); relative sd 3.1e-10; not exact
- units: kg
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.0000000028

### codata2022_m_u
- quantity: atomic mass constant
- form: m_u = m(12C)/12 = constant
- constants: m_u=1.66053906892e-27 (sd 0.00000000052e-27); relative sd 3.1e-10; not exact
- units: kg
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXIII, atomic mass constant
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.00000000052

### codata2022_sigma_t
- quantity: Thomson cross section
- form: sigma_e = (8*pi/3) * r_e^2 = constant
- constants: sigma_e=6.6524587051e-29 (sd 0.0000000062e-29); relative sd 9.3e-10; not exact
- units: m^2
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXIII
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.0000000062
- notes: The paper writes sigma_e (often called sigma_T). r_e = 2.8179403205(13)e-15 m. 1 m^2 = 1e4 cm^2.

### codata2022_alpha
- quantity: fine-structure constant
- form: alpha = e^2/(4*pi*eps0*hbar*c) = constant
- constants: alpha=7.2973525643e-3 (sd 0.0000000011e-3); 1/alpha=137.035999177 (sd 0.000000021); relative sd 1.6e-10; not exact
- units: dimensionless
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.0000000011, 0.000000021

### codata2022_ev
- quantity: electron volt in joule
- form: 1 eV = (e/C) J = constant
- constants: eV=1.602176634e-19 (exact)
- units: J
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text

### codata2022_n_a
- quantity: Avogadro constant
- form: N_A = constant
- constants: N_A=6.02214076e23 (exact)
- units: mol^-1
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXII (abbreviated list)
- planner_read: text

### codata2022_c1l
- quantity: first radiation constant for spectral radiance
- form: c1L = 2*h*c^2 sr^-1 = constant
- constants: c1L=1.191042972...e-16 (exact)
- units: W m^2 sr^-1
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXIII
- planner_read: text

### codata2022_c1
- quantity: first radiation constant
- form: c1 = 2*pi*h*c^2 = constant
- constants: c1=3.741771852...e-16 (exact)
- units: W m^2
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXIII
- planner_read: text

### codata2022_c2
- quantity: second radiation constant
- form: c2 = h*c/k = constant
- constants: c2=1.438776877...e-2 (exact)
- units: m K
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXIII
- planner_read: text

### codata2022_wien
- quantity: Wien displacement law constants
- form: b = lambda_max*T = c2/4.965114231...; b' = nu_max/T = 2.821439372... * c/c2 = constant
- constants: b=2.897771955...e-3 (exact); b'=5.878925757...e10 (exact)
- units: b in m K; b' in Hz K^-1
- scatter: none given
- valid: CODATA 2022 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Table XXXIII
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 5.878925757

### codata2018_g
- quantity: Newtonian constant of gravitation, CODATA 2018
- form: G = constant
- constants: G(2018)=G(2022)=6.67430e-11 (sd 0.00015e-11)
- units: m^3 kg^-1 s^-2
- scatter: none given
- valid: CODATA 2018 recommended set
- source: Mohr, Newell, Taylor, Tiesinga, 2024 (CODATA 2022 adjustment), arXiv:2409.03787
- locator: Section on comparison of 2022 and 2018 values (text below Table XXXVIII)
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.00015
- notes: The 2022 paper states the identity;

### iau2015_r_sun
- quantity: nominal solar radius
- form: R_sun_N = nominal conversion constant
- constants: R_sun_N=6.957e8 (exact)
- units: m
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: Based on the Haberreiter et al. 2008 photospheric radius 695658 +/- 140 km.

### iau2015_s_sun
- quantity: nominal total solar irradiance
- form: S_sun_N = nominal conversion constant
- constants: S_sun_N=1361 (exact)
- units: W m^-2 at 1 au
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: Measured estimate behind it: 1361 +/- 0.5 (Prsa rationale) or +/- 1, 2 sigma (resolution text).

### iau2015_l_sun
- quantity: nominal solar luminosity
- form: L_sun_N = nominal conversion constant
- constants: L_sun_N=3.828e26 (exact)
- units: W
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: Current best estimate in the paper: 3.8275 +/- 0.0014 e26 W; the nominal value is the rounded one. 1 W = 1e7 erg/s.

### iau2015_teff_sun
- quantity: nominal solar effective temperature
- form: T_sun_N = nominal conversion constant
- constants: T_sun_N=5772 (exact)
- units: K
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: Current best estimate 5772.0 +/- 0.8 K. Nominal values need not be mutually consistent with physical laws.

### iau2015_gm_sun
- quantity: nominal solar mass parameter
- form: (GM)_sun_N = nominal conversion constant
- constants: (GM)_sun_N=1.3271244e20 (exact)
- units: m^3 s^-2
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: Rounded to the precision where TCB and TDB values agree. There is no nominal solar mass in kg; see iau2015_mass_from_gm.

### iau2015_r_earth_eq
- quantity: nominal terrestrial equatorial radius
- form: R_Ee_N = nominal conversion constant
- constants: R_Ee_N=6.3781e6 (exact)
- units: m
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: Use the equatorial radius when "Earth radius" is not qualified. Zero-tide radius.

### iau2015_r_earth_pol
- quantity: nominal terrestrial polar radius
- form: R_Ep_N = nominal conversion constant
- constants: R_Ep_N=6.3568e6 (exact)
- units: m
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text

### iau2015_r_jup_eq
- quantity: nominal jovian equatorial radius
- form: R_Je_N = nominal conversion constant
- constants: R_Je_N=7.1492e7 (exact)
- units: m
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: One-bar radius; use the equatorial one when not qualified.

### iau2015_r_jup_pol
- quantity: nominal jovian polar radius
- form: R_Jp_N = nominal conversion constant
- constants: R_Jp_N=6.6854e7 (exact)
- units: m
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: One-bar radius.

### iau2015_gm_earth
- quantity: nominal terrestrial mass parameter
- form: (GM)_E_N = nominal conversion constant
- constants: (GM)_E_N=3.986004e14 (exact)
- units: m^3 s^-2
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: From IAU 2009 system, rounded.

### iau2015_gm_jup
- quantity: nominal jovian mass parameter
- form: (GM)_J_N = nominal conversion constant
- constants: (GM)_J_N=1.2668653e17 (exact)
- units: m^3 s^-2
- scatter: none given
- valid: exact by definition; a conversion factor, not a measured property
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Table 1; abstract
- planner_read: text
- notes: Jupiter without the Galilean satellites.

### iau2015_mass_from_gm
- quantity: mass in nominal units and in kg from GM
- form: M/M_sun_N = (GM)_object/(GM)_sun_N; M[kg] = (GM)_object/G
- constants: G = the value the publication names (the resolution gives CODATA 2014 G=6.67408e-11 (sd 0.00031e-11) as an example)
- units: GM in m^3 s^-2; M in kg
- scatter: none given
- valid: all publications (recommendation)
- source: Mamajek et al. 2015 (IAU 2015 Resolution B3 text), arXiv:1510.07674
- locator: Recommendations 4 and 5
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 6.67408, 0.00031
- notes: G must be stated with any mass in kg. M_sun[kg] = 1.3271244e20/G is derived, with the G that the user chose; do not hard-code it without the G.

### iau2015_mbol_absolute
- quantity: absolute bolometric magnitude zero point
- form: M_Bol = -2.5*log(L/L0) = -2.5*log(L) + 71.197425...
- constants: L0=3.0128e28 (exact); constant 71.197425... (truncated)
- units: L in W; M_Bol in mag
- scatter: none given
- valid: definition
- source: Mamajek et al. 2015 (IAU 2015 Resolution B2), arXiv:1510.06262
- locator: Eq. 1 and Eq. 2
- planner_read: text
- notes: For L in erg/s the additive constant changes (convert to W first).

### iau2015_mbol_apparent
- quantity: apparent bolometric magnitude zero point (irradiance)
- form: m_Bol = -2.5*log(f/f0) = -2.5*log(f) - 18.997351...
- constants: f0=2.518021002...e-8 (follows exactly from L0, au and pc); constant -18.997351...
- units: f in W m^-2; m_Bol in mag
- scatter: none given
- valid: definition
- source: Mamajek et al. 2015 (IAU 2015 Resolution B2), arXiv:1510.06262
- locator: Eq. 3 and Eq. 4
- planner_read: text
- notes: f0 is the irradiance from L0 at 10 pc.

### iau2015_mbol_sun
- quantity: solar absolute bolometric magnitude (nominal luminosity)
- form: M_Bol_sun = -2.5*log(L_sun_N/L0)
- constants: M_Bol_sun=4.739996... (nominally 4.74); m_Bol_sun=-26.832 (approx.)
- units: mag
- scatter: none given
- valid: nominal solar values
- source: Mamajek et al. 2015 (IAU 2015 Resolution B2), arXiv:1510.06262
- locator: Recommendation 1 and endnote 2; last sentence of recommendation 2
- planner_read: text
- notes: 4.74 is the rounded form; a program that needs consistency with L0 computes 4.739996.

### iau2012_au
- quantity: astronomical unit
- form: 1 au = 149597870700 m
- constants: au=149597870700 (exact, IAU 2012 Resolution B2)
- units: m
- scatter: none given
- valid: definition
- source: Mamajek et al. 2015 (B3 text), stating IAU 2012 Resolution B2, arXiv:1510.07674
- locator: Endnote 4
- planner_read: text
- notes: Do not confuse IAU 2012 B2 (au) with IAU 2015 B2 (bolometric magnitudes).

### iau2015_parsec
- quantity: parsec
- form: 1 pc = (648000/pi) au = 3.085677581491...e16 m
- constants: 648000/pi (exact); pc=3.085677581491...e16 (exact but irrational)
- units: m
- scatter: none given
- valid: definition
- source: Prsa et al. 2016 (IAU 2015 Resolution B3; AJ 152, 41 as cited by Willmer 2018), arXiv:1605.09788
- locator: Section 5
- planner_read: text
- notes: Also endnote 4 of arXiv:1510.06262. Hogg et al. 2002 use the rounded 3.086e16 m. 1605.09788 states this is in IAU 2015 B2.

### julian_year
- quantity: Julian year and day
- form: a = 365.25 d; d = 86400 s; a = 31557600 s (product, derived)
- constants: a=365.25 d (by definition of the unit); d=86400 s
- units: s
- scatter: none given
- valid: time unit for FITS; Julian epochs
- source: Rots et al. 2015 (Representations of time coordinates in FITS), arXiv:1409.7583
- locator: Section on time units (list of recommended units)
- planner_read: text
- notes: The paper also allows "yr" = a.

### eddington_pure_h
- quantity: Eddington luminosity, pure ionized hydrogen
- form: L_E = 4*pi*G*M*m_p*c/sigma_T
- constants: none fitted (values from CODATA blocks); the review rounds to 1.26e38*(M/M_sun) erg/s
- units: L in erg/s for cgs inputs, or W for SI inputs
- scatter: none given
- valid: spherical symmetry, electron scattering only
- source: Montesinos Armijo 2012 (Review: Accretion disk theory), arXiv:1203.6851
- locator: Section 2.2, Eq. 44
- planner_read: text
- notes: Compute from constants; m_p (not m_H) in this form. M_sun = (GM)_sun_N/G, so G*M = (M/M_sun)*(GM)_sun_N.

### eddington_kappa
- quantity: Eddington luminosity with electron scattering opacity
- form: L_Edd = 4*pi*G*M*c/kappa_es
- constants: kappa_es usually 0.4 cm^2 g^-1
- units: kappa in cm^2 g^-1 with cgs G, M, c
- scatter: none given
- valid: spherical; definition
- source: Yuan and Narayan (Hot accretion flows around black holes, Annu. Rev. A&A vol. 51), arXiv:1401.0586
- locator: Section 1, footnote 1
- planner_read: text
- notes: this review uses L_Edd = 0.1*Mdot_Edd*c^2.

### poutanen2007_eddington_x
- quantity: Eddington luminosity for hydrogen mass fraction X
- form: L_Edd = 4*pi*G*M*c/kappa; kappa = 0.2*(1+X) cm^2 g^-1
- constants: kappa coefficient 0.2 cm^2 g^-1; the paper rounds L = 1.5e38*m*1.7/(1+X) erg/s; solar X=0.7 assumed there
- units: m = M/M_sun; kappa in cm^2 g^-1
- scatter: none given
- valid: fully ionized gas, Thomson opacity
- source: Poutanen, Lipunova, Fabrika et al. 2007 (research paper, not a review), arXiv:astro-ph/0609274
- locator: Eq. 1 and the sentence after it
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.7
- notes: The 0.2 is a rounded value of sigma_T/(2 m_H); use constants if precision matters (kappa = sigma_T*(1+X)/(2*m_p) is derived). 1.
