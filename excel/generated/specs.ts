// Written by tools/gen_excel.py from capi/include/ricemath_edl.h; do not edit.
import type { Spec } from '../src/types.ts';

export const SPECS: Spec[] = [
 {
  "id": "ENTRY_BALLISTIC_COEFFICIENT",
  "module": "entry",
  "fn": "ballisticCoefficient",
  "args": [
   "mass",
   "dragCoefficient",
   "area"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_entry_ballistic_coefficient_propagate",
  "plead": null,
  "settings": false,
  "describe": "`entry::ballistic_coefficient_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result."
 },
 {
  "id": "ENTRY_BALLISTIC_ENTRY_SPEED",
  "module": "entry",
  "fn": "ballisticEntrySpeed",
  "args": [
   "entrySpeed",
   "entryAngle",
   "density",
   "scaleHeight",
   "ballisticCoefficient"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_entry_ballistic_entry_speed_propagate",
  "plead": null,
  "settings": false,
  "describe": "`entry::ballistic_entry_speed_u`: `inputs` has 5 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result."
 },
 {
  "id": "ENTRY_BALLISTIC_PEAK_DECELERATION",
  "module": "entry",
  "fn": "ballisticPeakDeceleration",
  "args": [
   "entrySpeed",
   "entryAngle",
   "scaleHeight"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_entry_ballistic_peak_deceleration_propagate",
  "plead": null,
  "settings": false,
  "describe": "`entry::ballistic_peak_deceleration_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result."
 },
 {
  "id": "ENTRY_BALLISTIC_PEAK_DECELERATION_G",
  "module": "entry",
  "fn": "ballisticPeakDecelerationG",
  "args": [
   "entrySpeed",
   "entryAngle",
   "scaleHeight"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_entry_ballistic_peak_deceleration_g_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "`entry::ballistic_peak_deceleration_g_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result."
 },
 {
  "id": "ENTRY_BALLISTIC_PEAK_DENSITY",
  "module": "entry",
  "fn": "ballisticPeakDensity",
  "args": [
   "ballisticCoefficient",
   "entryAngle",
   "scaleHeight"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_entry_ballistic_peak_density_propagate",
  "plead": null,
  "settings": false,
  "describe": "`entry::ballistic_peak_density_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result."
 },
 {
  "id": "ENTRY_BALLISTIC_PEAK_SPEED",
  "module": "entry",
  "fn": "ballisticPeakSpeed",
  "args": [
   "entrySpeed"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_entry_ballistic_peak_speed_propagate",
  "plead": null,
  "settings": false,
  "describe": "`entry::ballistic_peak_speed_u`: `inputs` has 1 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result."
 },
 {
  "id": "ENTRY_GLIDE_RANGE",
  "module": "entry",
  "fn": "glideRange",
  "args": [
   "radius",
   "gravity",
   "speed",
   "ld"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_entry_glide_range_propagate",
  "plead": null,
  "settings": false,
  "describe": "`entry::glide_range_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result."
 },
 {
  "id": "ENTRY_GLIDE_SPEED",
  "module": "entry",
  "fn": "glideSpeed",
  "args": [
   "radius",
   "gravity",
   "density",
   "ballisticCoefficient",
   "ld",
   "bank"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_entry_glide_speed_propagate",
  "plead": null,
  "settings": false,
  "describe": "`entry::glide_speed_u`: `inputs` has 6 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result."
 },
 {
  "id": "HEATING_ABLATED_MASS_PER_AREA",
  "module": "heating",
  "fn": "ablatedMassPerArea",
  "args": [
   "heatLoad",
   "effectiveHeatOfAblation"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_ablated_mass_per_area_propagate",
  "plead": null,
  "settings": false,
  "describe": "Ablated mass per area in kg/m^2, `Q/q*`."
 },
 {
  "id": "HEATING_CONVECTIVE_HEAT_FLUX",
  "module": "heating",
  "fn": "convectiveHeatFlux",
  "args": [
   "density",
   "speed",
   "noseRadius"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_convective_heat_flux_propagate",
  "plead": "key-first",
  "settings": true,
  "describe": "as `sutton_graves_mars` or `tr_r376_air`."
 },
 {
  "id": "HEATING_CONVECTIVE_HEAT_FLUX_ENTHALPY",
  "module": "heating",
  "fn": "convectiveHeatFluxEnthalpy",
  "args": [
   "stagnationPressure",
   "noseRadius",
   "stagnationEnthalpy",
   "wallEnthalpy"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_convective_heat_flux_enthalpy_propagate",
  "plead": "key-first",
  "settings": true,
  "describe": "Convective heat flux in W/m^2 of the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`."
 },
 {
  "id": "HEATING_FAY_RIDDELL_HEAT_FLUX",
  "module": "heating",
  "fn": "fayRiddellHeatFlux",
  "args": [
   "rhoE",
   "muE",
   "rhoW",
   "muW",
   "hE",
   "hW",
   "hDissociation",
   "prandtl",
   "lewis",
   "velocityGradient"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_fay_riddell_heat_flux_propagate",
  "plead": "key-first",
  "settings": true,
  "describe": "Fay and Riddell heat flux in W/m^2 with the set `fay_riddell_1958`."
 },
 {
  "id": "HEATING_NEWTONIAN_VELOCITY_GRADIENT",
  "module": "heating",
  "fn": "newtonianVelocityGradient",
  "args": [
   "noseRadius",
   "pE",
   "pInf",
   "rhoE"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_newtonian_velocity_gradient_propagate",
  "plead": null,
  "settings": false,
  "describe": "Newtonian velocity gradient at the stagnation point in 1/s."
 },
 {
  "id": "HEATING_RADIATIVE_EQUILIBRIUM_TEMPERATURE",
  "module": "heating",
  "fn": "radiativeEquilibriumTemperature",
  "args": [
   "heatFlux",
   "emissivity"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_radiative_equilibrium_temperature_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Radiative equilibrium wall temperature in K with the default settings."
 },
 {
  "id": "HEATING_RADIATIVE_HEAT_FLUX_VENUS",
  "module": "heating",
  "fn": "radiativeHeatFluxVenus",
  "args": [
   "density",
   "speed",
   "noseRadius"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_radiative_heat_flux_venus_propagate",
  "plead": "key-first",
  "settings": true,
  "describe": "Radiative heat flux for Venus entry in W/m^2 (speed up to 12000 m/s, nose radius 0.20 to 0.75 m)."
 },
 {
  "id": "HEATING_RECESSION_DEPTH",
  "module": "heating",
  "fn": "recessionDepth",
  "args": [
   "heatLoad",
   "effectiveHeatOfAblation",
   "density"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_recession_depth_propagate",
  "plead": null,
  "settings": false,
  "describe": "Recession depth in m, `Q/(q* rho)`."
 },
 {
  "id": "HEATING_SHOCK_STANDOFF_RATIO",
  "module": "heating",
  "fn": "shockStandoffRatio",
  "args": [
   "mach",
   "a",
   "b"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_heating_shock_standoff_ratio_propagate",
  "plead": null,
  "settings": false,
  "describe": "Shock standoff ratio `a exp(b/M^2)` for a Mach number above 1; `a` and `b` have no default."
 },
 {
  "id": "PARACHUTE_CANOPY_DIAMETER",
  "module": "parachute",
  "fn": "canopyDiameter",
  "args": [
   "dragArea",
   "dragCoefficient"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_parachute_canopy_diameter_propagate",
  "plead": null,
  "settings": false,
  "describe": "Nominal canopy diameter in m."
 },
 {
  "id": "PARACHUTE_DESCENT_RATE",
  "module": "parachute",
  "fn": "descentRate",
  "args": [
   "mass",
   "gravity",
   "density",
   "dragArea"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_parachute_descent_rate_propagate",
  "plead": null,
  "settings": false,
  "describe": "Steady descent rate in m/s."
 },
 {
  "id": "PARACHUTE_DRAG_AREA_FOR_RATE",
  "module": "parachute",
  "fn": "dragAreaForRate",
  "args": [
   "mass",
   "gravity",
   "density",
   "rate"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_parachute_drag_area_for_rate_propagate",
  "plead": null,
  "settings": false,
  "describe": "Drag area in m^2 for a steady descent rate."
 },
 {
  "id": "PARACHUTE_FILLING_TIME",
  "module": "parachute",
  "fn": "fillingTime",
  "args": [
   "fillConstant",
   "nominalDiameter",
   "speed"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_parachute_filling_time_propagate",
  "plead": null,
  "settings": false,
  "describe": "Filling time in s."
 },
 {
  "id": "PARACHUTE_OPENING_LOAD",
  "module": "parachute",
  "fn": "openingLoad",
  "args": [
   "dynamicPressure",
   "dragArea",
   "openingLoadFactor",
   "loadReductionFactor"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_parachute_opening_load_propagate",
  "plead": null,
  "settings": false,
  "describe": "Opening load in N."
 },
 {
  "id": "PARACHUTE_OPENING_LOAD_G",
  "module": "parachute",
  "fn": "openingLoadG",
  "args": [
   "dynamicPressure",
   "dragArea",
   "openingLoadFactor",
   "loadReductionFactor",
   "mass"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_parachute_opening_load_g_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Opening load as a multiple of standard gravity."
 },
 {
  "id": "PLASMA_CRITICAL_ELECTRON_DENSITY",
  "module": "plasma",
  "fn": "criticalElectronDensity",
  "args": [
   "frequency"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_plasma_critical_electron_density_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Electron density in 1/m^3 at which the plasma frequency equals `frequency_hz`."
 },
 {
  "id": "PLASMA_DEBYE_LENGTH",
  "module": "plasma",
  "fn": "debyeLength",
  "args": [
   "temperature",
   "electronDensity"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_plasma_debye_length_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Debye length in m."
 },
 {
  "id": "PLASMA_ELECTRON_DENSITY",
  "module": "plasma",
  "fn": "electronDensity",
  "args": [
   "temperature",
   "pressure",
   "ionizationEnergyEv",
   "partitionRatio"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_plasma_electron_density_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Electron density in 1/m^3 from the Saha equation."
 },
 {
  "id": "PLASMA_IONIZATION_FRACTION",
  "module": "plasma",
  "fn": "ionizationFraction",
  "args": [
   "temperature",
   "pressure",
   "ionizationEnergyEv",
   "partitionRatio"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_plasma_ionization_fraction_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Saha ionization fraction in (0, 1) of one kind of atom."
 },
 {
  "id": "PLASMA_IS_BLACKED_OUT",
  "module": "plasma",
  "fn": "isBlackedOut",
  "args": [
   "electronDensity",
   "frequency"
  ],
  "out": "boolean",
  "u": false,
  "propagate": null,
  "plead": null,
  "settings": true,
  "describe": "Writes 1 to `out_flag` when the frequency is below the plasma frequency (blackout), else 0."
 },
 {
  "id": "PLASMA_LAYER_ATTENUATION_DB",
  "module": "plasma",
  "fn": "layerAttenuationDb",
  "args": [
   "electronDensity",
   "frequency",
   "collisionFrequency",
   "thickness"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_plasma_layer_attenuation_db_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Attenuation in dB of a layer of constant density."
 },
 {
  "id": "PLASMA_PLASMA_ATTENUATION_DB_PER_M",
  "module": "plasma",
  "fn": "plasmaAttenuationDbPerM",
  "args": [
   "electronDensity",
   "frequency",
   "collisionFrequency"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_plasma_plasma_attenuation_db_per_m_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Attenuation of a wave in a plasma in dB/m."
 },
 {
  "id": "PLASMA_PLASMA_FREQUENCY",
  "module": "plasma",
  "fn": "plasmaFrequency",
  "args": [
   "electronDensity"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_plasma_plasma_frequency_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Plasma frequency in Hz."
 },
 {
  "id": "PLASMA_PLASMA_REFRACTIVE_INDEX",
  "module": "plasma",
  "fn": "plasmaRefractiveIndex",
  "args": [
   "electronDensity",
   "frequency",
   "collisionFrequency"
  ],
  "out": "number",
  "u": true,
  "propagate": "rm_edl_plasma_plasma_refractive_index_propagate",
  "plead": "settings",
  "settings": true,
  "describe": "Refractive index of a cold plasma: real part to `out_re`, imaginary part (at most 0) to `out_im`."
 }
];

export const FIXED_IDS: string[] = ["SETTINGS_DEFAULTS", "SETTINGS_FROM_YAML", "SETTINGS_FROM_ENV", "SETTINGS_SET", "SETTINGS_SET_FRACTION", "SETTINGS_VALIDATE", "SETTINGS_YAML", "SETTINGS_DESCRIBE"];
