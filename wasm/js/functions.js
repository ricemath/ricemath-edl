// Written by tools/gen_wasm_js.py; do not edit.
// Not in the table (arrays, structs, batch, propagate, budget): entry_ballistic_coefficient_propagate, entry_ballistic_entry_speed_batch, entry_ballistic_entry_speed_propagate, entry_ballistic_peak_deceleration_g_propagate, entry_ballistic_peak_deceleration_propagate, entry_ballistic_peak_density_propagate, entry_ballistic_peak_speed_propagate, entry_glide_range_propagate, entry_glide_speed_propagate, heating_ablated_mass_per_area_propagate, heating_convective_heat_flux_batch, heating_convective_heat_flux_enthalpy_propagate, heating_convective_heat_flux_propagate, heating_fay_riddell_heat_flux_propagate, heating_mixture_coefficient, heating_newtonian_velocity_gradient_propagate, heating_radiative_equilibrium_temperature_propagate, heating_radiative_heat_flux_venus_propagate, heating_recession_depth_propagate, heating_shock_standoff_ratio_propagate, parachute_canopy_diameter_batch, parachute_canopy_diameter_propagate, parachute_descent_rate_batch, parachute_descent_rate_propagate, parachute_drag_area_for_rate_batch, parachute_drag_area_for_rate_propagate, parachute_filling_time_batch, parachute_filling_time_propagate, parachute_landing_ellipse, parachute_opening_load_g_propagate, parachute_opening_load_propagate, parachute_wind_drift, parachute_within_deployment_limits, plasma_critical_electron_density_propagate, plasma_debye_length_propagate, plasma_electron_density_propagate, plasma_ionization_fraction_propagate, plasma_layer_attenuation_db_propagate, plasma_plasma_attenuation_db_per_m_batch, plasma_plasma_attenuation_db_per_m_propagate, plasma_plasma_frequency_batch, plasma_plasma_frequency_propagate, plasma_plasma_refractive_index_propagate
export const TABLE = {
 "entry": {
  "ballisticCoefficient": {
   "args": [
    "mass",
    "dragCoefficient",
    "area"
   ],
   "out": "f64",
   "u": "rm_edl_entry_ballistic_coefficient_u"
  },
  "ballisticEntrySpeed": {
   "args": [
    "entrySpeed",
    "entryAngle",
    "density",
    "scaleHeight",
    "ballisticCoefficient"
   ],
   "out": "f64",
   "u": "rm_edl_entry_ballistic_entry_speed_u"
  },
  "ballisticPeakDeceleration": {
   "args": [
    "entrySpeed",
    "entryAngle",
    "scaleHeight"
   ],
   "out": "f64",
   "u": "rm_edl_entry_ballistic_peak_deceleration_u"
  },
  "ballisticPeakDecelerationG": {
   "args": [
    "entrySpeed",
    "entryAngle",
    "scaleHeight"
   ],
   "out": "f64",
   "u": "rm_edl_entry_ballistic_peak_deceleration_g_u",
   "ulead": "settings"
  },
  "ballisticPeakDensity": {
   "args": [
    "ballisticCoefficient",
    "entryAngle",
    "scaleHeight"
   ],
   "out": "f64",
   "u": "rm_edl_entry_ballistic_peak_density_u"
  },
  "ballisticPeakSpeed": {
   "args": [
    "entrySpeed"
   ],
   "out": "f64",
   "u": "rm_edl_entry_ballistic_peak_speed_u"
  },
  "glideRange": {
   "args": [
    "radius",
    "gravity",
    "speed",
    "ld"
   ],
   "out": "f64",
   "u": "rm_edl_entry_glide_range_u"
  },
  "glideSpeed": {
   "args": [
    "radius",
    "gravity",
    "density",
    "ballisticCoefficient",
    "ld",
    "bank"
   ],
   "out": "f64",
   "u": "rm_edl_entry_glide_speed_u"
  }
 },
 "heating": {
  "ablatedMassPerArea": {
   "args": [
    "heatLoad",
    "effectiveHeatOfAblation"
   ],
   "out": "f64",
   "base": "rm_edl_heating_ablated_mass_per_area",
   "u": "rm_edl_heating_ablated_mass_per_area_u"
  },
  "convectiveHeatFlux": {
   "args": [
    "density",
    "speed",
    "noseRadius"
   ],
   "out": "f64",
   "base": "rm_edl_heating_convective_heat_flux",
   "blead": "key-last",
   "u": "rm_edl_heating_convective_heat_flux_u",
   "ulead": "key-first"
  },
  "convectiveHeatFluxEnthalpy": {
   "args": [
    "stagnationPressure",
    "noseRadius",
    "stagnationEnthalpy",
    "wallEnthalpy"
   ],
   "out": "f64",
   "base": "rm_edl_heating_convective_heat_flux_enthalpy",
   "blead": "key-last",
   "u": "rm_edl_heating_convective_heat_flux_enthalpy_u",
   "ulead": "key-first"
  },
  "fayRiddellHeatFlux": {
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
   "out": "f64",
   "base": "rm_edl_heating_fay_riddell_heat_flux",
   "with": "rm_edl_heating_fay_riddell_heat_flux_with",
   "wlead": "key-first",
   "u": "rm_edl_heating_fay_riddell_heat_flux_u",
   "ulead": "key-first"
  },
  "newtonianVelocityGradient": {
   "args": [
    "noseRadius",
    "pE",
    "pInf",
    "rhoE"
   ],
   "out": "f64",
   "base": "rm_edl_heating_newtonian_velocity_gradient",
   "u": "rm_edl_heating_newtonian_velocity_gradient_u"
  },
  "radiativeEquilibriumTemperature": {
   "args": [
    "heatFlux",
    "emissivity"
   ],
   "out": "f64",
   "base": "rm_edl_heating_radiative_equilibrium_temperature",
   "with": "rm_edl_heating_radiative_equilibrium_temperature_with",
   "wlead": "settings",
   "u": "rm_edl_heating_radiative_equilibrium_temperature_u",
   "ulead": "settings"
  },
  "radiativeHeatFluxVenus": {
   "args": [
    "density",
    "speed",
    "noseRadius"
   ],
   "out": "f64",
   "base": "rm_edl_heating_radiative_heat_flux_venus",
   "with": "rm_edl_heating_radiative_heat_flux_venus_with",
   "wlead": "key-first",
   "u": "rm_edl_heating_radiative_heat_flux_venus_u",
   "ulead": "key-first"
  },
  "recessionDepth": {
   "args": [
    "heatLoad",
    "effectiveHeatOfAblation",
    "density"
   ],
   "out": "f64",
   "base": "rm_edl_heating_recession_depth",
   "u": "rm_edl_heating_recession_depth_u"
  },
  "shockStandoffRatio": {
   "args": [
    "mach",
    "a",
    "b"
   ],
   "out": "f64",
   "base": "rm_edl_heating_shock_standoff_ratio",
   "u": "rm_edl_heating_shock_standoff_ratio_u"
  }
 },
 "parachute": {
  "canopyDiameter": {
   "args": [
    "dragArea",
    "dragCoefficient"
   ],
   "out": "f64",
   "base": "rm_edl_parachute_canopy_diameter",
   "u": "rm_edl_parachute_canopy_diameter_u"
  },
  "descentRate": {
   "args": [
    "mass",
    "gravity",
    "density",
    "dragArea"
   ],
   "out": "f64",
   "base": "rm_edl_parachute_descent_rate",
   "u": "rm_edl_parachute_descent_rate_u"
  },
  "dragAreaForRate": {
   "args": [
    "mass",
    "gravity",
    "density",
    "rate"
   ],
   "out": "f64",
   "base": "rm_edl_parachute_drag_area_for_rate",
   "u": "rm_edl_parachute_drag_area_for_rate_u"
  },
  "fillingTime": {
   "args": [
    "fillConstant",
    "nominalDiameter",
    "speed"
   ],
   "out": "f64",
   "base": "rm_edl_parachute_filling_time",
   "u": "rm_edl_parachute_filling_time_u"
  },
  "openingLoad": {
   "args": [
    "dynamicPressure",
    "dragArea",
    "openingLoadFactor",
    "loadReductionFactor"
   ],
   "out": "f64",
   "base": "rm_edl_parachute_opening_load",
   "u": "rm_edl_parachute_opening_load_u"
  },
  "openingLoadG": {
   "args": [
    "dynamicPressure",
    "dragArea",
    "openingLoadFactor",
    "loadReductionFactor",
    "mass"
   ],
   "out": "f64",
   "base": "rm_edl_parachute_opening_load_g",
   "with": "rm_edl_parachute_opening_load_g_with",
   "wlead": "settings",
   "u": "rm_edl_parachute_opening_load_g_u",
   "ulead": "settings"
  }
 },
 "plasma": {
  "criticalElectronDensity": {
   "args": [
    "frequency"
   ],
   "out": "f64",
   "base": "rm_edl_plasma_critical_electron_density",
   "with": "rm_edl_plasma_critical_electron_density_with",
   "wlead": "settings",
   "u": "rm_edl_plasma_critical_electron_density_u",
   "ulead": "settings"
  },
  "debyeLength": {
   "args": [
    "temperature",
    "electronDensity"
   ],
   "out": "f64",
   "base": "rm_edl_plasma_debye_length",
   "with": "rm_edl_plasma_debye_length_with",
   "wlead": "settings",
   "u": "rm_edl_plasma_debye_length_u",
   "ulead": "settings"
  },
  "electronDensity": {
   "args": [
    "temperature",
    "pressure",
    "ionizationEnergyEv",
    "partitionRatio"
   ],
   "out": "f64",
   "base": "rm_edl_plasma_electron_density",
   "with": "rm_edl_plasma_electron_density_with",
   "wlead": "settings",
   "u": "rm_edl_plasma_electron_density_u",
   "ulead": "settings"
  },
  "ionizationFraction": {
   "args": [
    "temperature",
    "pressure",
    "ionizationEnergyEv",
    "partitionRatio"
   ],
   "out": "f64",
   "base": "rm_edl_plasma_ionization_fraction",
   "with": "rm_edl_plasma_ionization_fraction_with",
   "wlead": "settings",
   "u": "rm_edl_plasma_ionization_fraction_u",
   "ulead": "settings"
  },
  "isBlackedOut": {
   "args": [
    "electronDensity",
    "frequency"
   ],
   "out": "bool",
   "base": "rm_edl_plasma_is_blacked_out",
   "with": "rm_edl_plasma_is_blacked_out_with",
   "wlead": "settings"
  },
  "layerAttenuationDb": {
   "args": [
    "electronDensity",
    "frequency",
    "collisionFrequency",
    "thickness"
   ],
   "out": "f64",
   "base": "rm_edl_plasma_layer_attenuation_db",
   "with": "rm_edl_plasma_layer_attenuation_db_with",
   "wlead": "settings",
   "u": "rm_edl_plasma_layer_attenuation_db_u",
   "ulead": "settings"
  },
  "plasmaAttenuationDbPerM": {
   "args": [
    "electronDensity",
    "frequency",
    "collisionFrequency"
   ],
   "out": "f64",
   "base": "rm_edl_plasma_plasma_attenuation_db_per_m",
   "with": "rm_edl_plasma_plasma_attenuation_db_per_m_with",
   "wlead": "settings",
   "u": "rm_edl_plasma_plasma_attenuation_db_per_m_u",
   "ulead": "settings"
  },
  "plasmaFrequency": {
   "args": [
    "electronDensity"
   ],
   "out": "f64",
   "base": "rm_edl_plasma_plasma_frequency",
   "with": "rm_edl_plasma_plasma_frequency_with",
   "wlead": "settings",
   "u": "rm_edl_plasma_plasma_frequency_u",
   "ulead": "settings"
  },
  "plasmaRefractiveIndex": {
   "args": [
    "electronDensity",
    "frequency",
    "collisionFrequency"
   ],
   "out": "f64",
   "base": "rm_edl_plasma_plasma_refractive_index",
   "with": "rm_edl_plasma_plasma_refractive_index_with",
   "wlead": "settings",
   "u": "rm_edl_plasma_plasma_refractive_index_u",
   "ulead": "settings"
  }
 }
};
