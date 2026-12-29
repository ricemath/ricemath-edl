/* ricemath_edl.h: C interface of ricemath-edl. Written by tools/gen_capi.py; do not edit. */
#ifndef RICEMATH_EDL_H
#define RICEMATH_EDL_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The settings are an opaque block of the caller: rm_edl_settings_size() bytes,
   aligned to rm_edl_settings_align(). Texts are (pointer, length) pairs, UTF-8, no NUL.
   Each function returns a status; 0 is success. After an error the outputs are unchanged. */
typedef struct rm_edl_settings rm_edl_settings;

/* Success. */
#define RM_EDL_OK 0
/* A pointer argument is null. */
#define RM_EDL_NULL_POINTER 1
/* An internal error (a panic that the boundary caught). */
#define RM_EDL_INTERNAL 2
/* An argument is not valid: text that is not UTF-8, a misaligned block or an index outside the list. */
#define RM_EDL_BAD_ARGUMENT 3
/* A batch call: the result buffer has not the length of the inputs. */
#define RM_EDL_LENGTH_MISMATCH 4
/* `Error::OutOfRange`. */
#define RM_EDL_OUT_OF_RANGE 10
/* `Error::NotFinite`. */
#define RM_EDL_NOT_FINITE 11
/* `Error::BadSetting`. */
#define RM_EDL_BAD_SETTING 12
/* `UncertainError::BadStdDev`. */
#define RM_EDL_BAD_STD_DEV 20
/* `UncertainError::BadCorrelation`. */
#define RM_EDL_BAD_CORRELATION 21
/* `UncertainError::Unavailable`. */
#define RM_EDL_UNAVAILABLE 22
/* `ConfigErrorKind::UnknownKey`. */
#define RM_EDL_CONFIG_UNKNOWN_KEY 30
/* `ConfigErrorKind::UnknownSet`. */
#define RM_EDL_CONFIG_UNKNOWN_SET 31
/* `ConfigErrorKind::BadNumber`. */
#define RM_EDL_CONFIG_BAD_NUMBER 32
/* `ConfigErrorKind::OutOfRange`. */
#define RM_EDL_CONFIG_OUT_OF_RANGE 33
/* `ConfigErrorKind::NegativeStdDev`. */
#define RM_EDL_CONFIG_NEGATIVE_STD_DEV 34
/* `ConfigErrorKind::BadSyntax`. */
#define RM_EDL_CONFIG_BAD_SYNTAX 35
/* `ConfigErrorKind::TooDeep`. */
#define RM_EDL_CONFIG_TOO_DEEP 36
/* `ConfigErrorKind::DuplicateKey`. */
#define RM_EDL_CONFIG_DUPLICATE_KEY 37
/* `ConfigErrorKind::DuplicateSection`. */
#define RM_EDL_CONFIG_DUPLICATE_SECTION 38
/* `ConfigErrorKind::NotSupported`. */
#define RM_EDL_CONFIG_NOT_SUPPORTED 39
/* No warning. */
#define RM_EDL_WARNING_NONE 0
/* `WarningKind::NearLimit`. */
#define RM_EDL_WARNING_NEAR_LIMIT 1
/* `WarningKind::OutsideCalibration`. */
#define RM_EDL_WARNING_OUTSIDE_CALIBRATION 2

/* A measured number. */
typedef struct {
  double value;
  double std_dev;
} rm_edl_measured_t;

/* An uncertain result. `warning_input` is static text (not NUL-terminated) of `warning_input_len` bytes. */
typedef struct {
  double value;
  double std_dev;
  int32_t warning_kind;
  const uint8_t *warning_input;
  size_t warning_input_len;
} rm_edl_uncertain_t;

/* A budget of an uncertain result. */
typedef struct {
  double value;
  double from_inputs;
  double from_settings;
  double scatter;
  double total;
  int32_t warning_kind;
  const uint8_t *warning_input;
  size_t warning_input_len;
} rm_edl_budget_t;

/* The detail of an error: the status, the argument name, the reason, and for config text the */
/* line (first line 1) and the byte range. The texts are static and not NUL-terminated. */
typedef struct {
  int32_t kind;
  const uint8_t *argument;
  size_t argument_len;
  const uint8_t *reason;
  size_t reason_len;
  uint32_t line;
  uint32_t start;
  uint32_t end;
} rm_edl_detail_t;

/* One entry of the list of settings. The texts are static and not NUL-terminated. */
typedef struct {
  const uint8_t *key;
  size_t key_len;
  const uint8_t *unit;
  size_t unit_len;
  const uint8_t *citation;
  size_t citation_len;
  const uint8_t *locator;
  size_t locator_len;
  const uint8_t *text;
  size_t text_len;
  int32_t exact;
} rm_edl_setting_info_t;

/* Limits of the caller for the deployment: a Mach range and a dynamic pressure range in Pa. */
typedef struct {
  double mach_min;
  double mach_max;
  double dynamic_pressure_min_pa;
  double dynamic_pressure_max_pa;
} rm_edl_deployment_limits_t;

/* The answer of `rm_edl_parachute_within_deployment_limits`: 1 when that limit is passed, else 0. */
typedef struct {
  int32_t mach_min;
  int32_t mach_max;
  int32_t dynamic_pressure_min;
  int32_t dynamic_pressure_max;
  int32_t all;
} rm_edl_limit_check_t;

/* The drift over layers: east and north in m, the descent time in s. */
typedef struct {
  double east_m;
  double north_m;
  double time_s;
} rm_edl_wind_drift_t;

/* The landing ellipse: half axes in m, angle in rad and the share inside. */
typedef struct {
  double major_m;
  double minor_m;
  double angle_rad;
  double share_inside;
} rm_edl_landing_ellipse_t;

/* The size in bytes of the settings block. */
size_t rm_edl_settings_size(void);

/* The alignment in bytes of the settings block. */
size_t rm_edl_settings_align(void);

/* Writes the default settings to the block `out` of the caller (`rm_edl_settings_size` bytes, */
/* aligned to `rm_edl_settings_align`). */
int32_t rm_edl_settings_default(rm_edl_settings *out, rm_edl_detail_t *detail);

/* Reads a number by key. The key `name_sd` gives the standard deviation of `name` as `value`. */
int32_t rm_edl_settings_get(const rm_edl_settings *settings, const uint8_t *key, size_t key_len, rm_edl_measured_t *out, rm_edl_detail_t *detail);

/* Sets a number by key, with its value and standard deviation. For `name_sd`, `value` is the */
/* standard deviation. */
int32_t rm_edl_settings_set(rm_edl_settings *settings, const uint8_t *key, size_t key_len, double value, double std_dev, rm_edl_detail_t *detail);

/* Sets a number by key to the fraction `num/den`. */
int32_t rm_edl_settings_set_fraction(rm_edl_settings *settings, const uint8_t *key, size_t key_len, int64_t num, int64_t den, rm_edl_detail_t *detail);

/* Selects a named set for a set field. */
int32_t rm_edl_settings_set_named(rm_edl_settings *settings, const uint8_t *key, size_t key_len, const uint8_t *set_key, size_t set_key_len, rm_edl_detail_t *detail);

/* Applies the text of a `.yml` file; writes the number of lines applied to `applied`. */
int32_t rm_edl_settings_apply_yaml(rm_edl_settings *settings, const uint8_t *text_ptr, size_t text_len, size_t *applied, rm_edl_detail_t *detail);

/* Applies the text of a `.env` file; writes the number of lines applied to `applied`. */
int32_t rm_edl_settings_apply_env_text(rm_edl_settings *settings, const uint8_t *text_ptr, size_t text_len, size_t *applied, rm_edl_detail_t *detail);

/* Applies one environment variable; `applied` is 1, or 0 when the name is not for this library. */
int32_t rm_edl_settings_apply_env_var(rm_edl_settings *settings, const uint8_t *name, size_t name_len, const uint8_t *value, size_t value_len, int32_t *applied, rm_edl_detail_t *detail);

/* Writes the settings as config text to `buf` (`cap` bytes, no terminating NUL) and the needed */
/* size in bytes to `needed`. When `needed` is more than `cap`, the text is cut and not complete. */
int32_t rm_edl_settings_yaml(const rm_edl_settings *settings, uint8_t *buf, size_t cap, size_t *needed, rm_edl_detail_t *detail);

/* The fingerprint (FNV-1a, 64 bit) of the config text of the settings. */
int32_t rm_edl_settings_fingerprint(const rm_edl_settings *settings, uint64_t *out, rm_edl_detail_t *detail);

/* Checks that each value is finite and in its range. */
int32_t rm_edl_settings_validate(const rm_edl_settings *settings, rm_edl_detail_t *detail);

/* The number of entries of the list of settings. */
size_t rm_edl_settings_info_count(void);

/* The entry `index` of the list of settings: key, unit, citation, locator and text. */
int32_t rm_edl_settings_info(size_t index, rm_edl_setting_info_t *out, rm_edl_detail_t *detail);

/* Stagnation-point convective heat flux in W/m^2, `k sqrt(rho/R_n) V^3`. `set_key` is a key such */
/* as `sutton_graves_mars` or `tr_r376_air`. */
int32_t rm_edl_heating_convective_heat_flux(double density_kg_per_m3, double speed_m_per_s, double nose_radius_m, const uint8_t *set_key, size_t set_key_len, double *out_w_per_m2, rm_edl_detail_t *detail);

/* Convective heat flux in W/m^2 of the form of NASA TR R-376, `K sqrt(p_s/R_n) (h_s - h_w)`. */
int32_t rm_edl_heating_convective_heat_flux_enthalpy(double stagnation_pressure_pa, double nose_radius_m, double stagnation_enthalpy_j_per_kg, double wall_enthalpy_j_per_kg, const uint8_t *set_key, size_t set_key_len, double *out_w_per_m2, rm_edl_detail_t *detail);

/* The coefficient `K` of a gas mixture: `count` base gases, each with a set key (pointer in */
/* `keys`, length in `key_lens`) and a mass fraction in `mass_fractions`. */
int32_t rm_edl_heating_mixture_coefficient(const uint8_t *const *keys, const size_t *key_lens, const double *mass_fractions, size_t count, rm_edl_measured_t *out, rm_edl_detail_t *detail);

/* Newtonian velocity gradient at the stagnation point in 1/s. */
int32_t rm_edl_heating_newtonian_velocity_gradient(double nose_radius_m, double edge_pressure_pa, double free_stream_pressure_pa, double edge_density_kg_per_m3, double *out_per_s, rm_edl_detail_t *detail);

/* Fay and Riddell heat flux in W/m^2 with the set `fay_riddell_1958`. */
int32_t rm_edl_heating_fay_riddell_heat_flux(double rho_e_kg_per_m3, double mu_e_pa_s, double rho_w_kg_per_m3, double mu_w_pa_s, double h_e_j_per_kg, double h_w_j_per_kg, double h_dissociation_j_per_kg, double prandtl, double lewis, double velocity_gradient_per_s, double *out_w_per_m2, rm_edl_detail_t *detail);

/* As `rm_edl_heating_fay_riddell_heat_flux`, with the set by key (the only key is `fay_riddell_1958`). */
int32_t rm_edl_heating_fay_riddell_heat_flux_with(const uint8_t *set_key, size_t set_key_len, double rho_e_kg_per_m3, double mu_e_pa_s, double rho_w_kg_per_m3, double mu_w_pa_s, double h_e_j_per_kg, double h_w_j_per_kg, double h_dissociation_j_per_kg, double prandtl, double lewis, double velocity_gradient_per_s, double *out_w_per_m2, rm_edl_detail_t *detail);

/* Radiative heat flux for Venus entry in W/m^2 (speed up to 12000 m/s, nose radius 0.20 to 0.75 m). */
int32_t rm_edl_heating_radiative_heat_flux_venus(double density_kg_per_m3, double speed_m_per_s, double nose_radius_m, double *out_w_per_m2, rm_edl_detail_t *detail);

/* As `rm_edl_heating_radiative_heat_flux_venus`, with the set by key (the only key is the key of the shipped Venus set). */
int32_t rm_edl_heating_radiative_heat_flux_venus_with(const uint8_t *set_key, size_t set_key_len, double density_kg_per_m3, double speed_m_per_s, double nose_radius_m, double *out_w_per_m2, rm_edl_detail_t *detail);

/* Radiative equilibrium wall temperature in K with the default settings. */
int32_t rm_edl_heating_radiative_equilibrium_temperature(double heat_flux_w_per_m2, double emissivity, double *out_k, rm_edl_detail_t *detail);

/* As `rm_edl_heating_radiative_equilibrium_temperature`, with the settings block of the caller. */
int32_t rm_edl_heating_radiative_equilibrium_temperature_with(const rm_edl_settings *settings, double heat_flux_w_per_m2, double emissivity, double *out_k, rm_edl_detail_t *detail);

/* Ablated mass per area in kg/m^2, `Q/q*`. */
int32_t rm_edl_heating_ablated_mass_per_area(double heat_load_j_per_m2, double effective_heat_of_ablation_j_per_kg, double *out_kg_per_m2, rm_edl_detail_t *detail);

/* Recession depth in m, `Q/(q* rho)`. */
int32_t rm_edl_heating_recession_depth(double heat_load_j_per_m2, double effective_heat_of_ablation_j_per_kg, double density_kg_per_m3, double *out_m, rm_edl_detail_t *detail);

/* Shock standoff ratio `a exp(b/M^2)` for a Mach number above 1; `a` and `b` have no default. */
int32_t rm_edl_heating_shock_standoff_ratio(double mach, double a, double b, double *out_ratio, rm_edl_detail_t *detail);

/* Saha ionization fraction in (0, 1) of one kind of atom. */
int32_t rm_edl_plasma_ionization_fraction(double temperature_k, double pressure_pa, double ionization_energy_ev, double partition_ratio, double *out_fraction, rm_edl_detail_t *detail);

/* Saha ionization fraction in (0, 1) of one kind of atom. With the settings block of the caller. */
int32_t rm_edl_plasma_ionization_fraction_with(const rm_edl_settings *settings, double temperature_k, double pressure_pa, double ionization_energy_ev, double partition_ratio, double *out_fraction, rm_edl_detail_t *detail);

/* Electron density in 1/m^3 from the Saha equation. */
int32_t rm_edl_plasma_electron_density(double temperature_k, double pressure_pa, double ionization_energy_ev, double partition_ratio, double *out_per_m3, rm_edl_detail_t *detail);

/* Electron density in 1/m^3 from the Saha equation. With the settings block of the caller. */
int32_t rm_edl_plasma_electron_density_with(const rm_edl_settings *settings, double temperature_k, double pressure_pa, double ionization_energy_ev, double partition_ratio, double *out_per_m3, rm_edl_detail_t *detail);

/* Plasma frequency in Hz. */
int32_t rm_edl_plasma_plasma_frequency(double electron_density_per_m3, double *out_hz, rm_edl_detail_t *detail);

/* Plasma frequency in Hz. With the settings block of the caller. */
int32_t rm_edl_plasma_plasma_frequency_with(const rm_edl_settings *settings, double electron_density_per_m3, double *out_hz, rm_edl_detail_t *detail);

/* Electron density in 1/m^3 at which the plasma frequency equals `frequency_hz`. */
int32_t rm_edl_plasma_critical_electron_density(double frequency_hz, double *out_per_m3, rm_edl_detail_t *detail);

/* Electron density in 1/m^3 at which the plasma frequency equals `frequency_hz`. With the settings block of the caller. */
int32_t rm_edl_plasma_critical_electron_density_with(const rm_edl_settings *settings, double frequency_hz, double *out_per_m3, rm_edl_detail_t *detail);

/* Debye length in m. */
int32_t rm_edl_plasma_debye_length(double temperature_k, double electron_density_per_m3, double *out_m, rm_edl_detail_t *detail);

/* Debye length in m. With the settings block of the caller. */
int32_t rm_edl_plasma_debye_length_with(const rm_edl_settings *settings, double temperature_k, double electron_density_per_m3, double *out_m, rm_edl_detail_t *detail);

/* Attenuation of a wave in a plasma in dB/m. */
int32_t rm_edl_plasma_plasma_attenuation_db_per_m(double electron_density_per_m3, double frequency_hz, double collision_frequency_per_s, double *out_db_per_m, rm_edl_detail_t *detail);

/* Attenuation of a wave in a plasma in dB/m. With the settings block of the caller. */
int32_t rm_edl_plasma_plasma_attenuation_db_per_m_with(const rm_edl_settings *settings, double electron_density_per_m3, double frequency_hz, double collision_frequency_per_s, double *out_db_per_m, rm_edl_detail_t *detail);

/* Attenuation in dB of a layer of constant density. */
int32_t rm_edl_plasma_layer_attenuation_db(double electron_density_per_m3, double frequency_hz, double collision_frequency_per_s, double thickness_m, double *out_db, rm_edl_detail_t *detail);

/* Attenuation in dB of a layer of constant density. With the settings block of the caller. */
int32_t rm_edl_plasma_layer_attenuation_db_with(const rm_edl_settings *settings, double electron_density_per_m3, double frequency_hz, double collision_frequency_per_s, double thickness_m, double *out_db, rm_edl_detail_t *detail);

/* Refractive index of a cold plasma: real part to `out_re`, imaginary part (at most 0) to `out_im`. */
int32_t rm_edl_plasma_plasma_refractive_index(double electron_density_per_m3, double frequency_hz, double collision_frequency_per_s, double *out_re, double *out_im, rm_edl_detail_t *detail);

/* Refractive index of a cold plasma: real part to `out_re`, imaginary part (at most 0) to `out_im`. With the settings block of the caller. */
int32_t rm_edl_plasma_plasma_refractive_index_with(const rm_edl_settings *settings, double electron_density_per_m3, double frequency_hz, double collision_frequency_per_s, double *out_re, double *out_im, rm_edl_detail_t *detail);

/* Writes 1 to `out_flag` when the frequency is below the plasma frequency (blackout), else 0. */
int32_t rm_edl_plasma_is_blacked_out(double electron_density_per_m3, double frequency_hz, int32_t *out_flag, rm_edl_detail_t *detail);

/* Writes 1 to `out_flag` when the frequency is below the plasma frequency (blackout), else 0. With the settings block of the caller. */
int32_t rm_edl_plasma_is_blacked_out_with(const rm_edl_settings *settings, double electron_density_per_m3, double frequency_hz, int32_t *out_flag, rm_edl_detail_t *detail);

/* Steady descent rate in m/s. */
int32_t rm_edl_parachute_descent_rate(double mass_kg, double gravity_m_per_s2, double density_kg_per_m3, double drag_area_m2, double *out_m_per_s, rm_edl_detail_t *detail);

/* Drag area in m^2 for a steady descent rate. */
int32_t rm_edl_parachute_drag_area_for_rate(double mass_kg, double gravity_m_per_s2, double density_kg_per_m3, double rate_m_per_s, double *out_m2, rm_edl_detail_t *detail);

/* Nominal canopy diameter in m. */
int32_t rm_edl_parachute_canopy_diameter(double drag_area_m2, double drag_coefficient, double *out_m, rm_edl_detail_t *detail);

/* Filling time in s. */
int32_t rm_edl_parachute_filling_time(double fill_constant, double nominal_diameter_m, double speed_m_per_s, double *out_s, rm_edl_detail_t *detail);

/* Opening load in N. */
int32_t rm_edl_parachute_opening_load(double dynamic_pressure_pa, double drag_area_m2, double opening_load_factor, double load_reduction_factor, double *out_n, rm_edl_detail_t *detail);

/* Opening load as a multiple of standard gravity. */
int32_t rm_edl_parachute_opening_load_g(double dynamic_pressure_pa, double drag_area_m2, double opening_load_factor, double load_reduction_factor, double mass_kg, double *out_g, rm_edl_detail_t *detail);

/* Opening load as a multiple of standard gravity. With the settings block of the caller. */
int32_t rm_edl_parachute_opening_load_g_with(const rm_edl_settings *settings, double dynamic_pressure_pa, double drag_area_m2, double opening_load_factor, double load_reduction_factor, double mass_kg, double *out_g, rm_edl_detail_t *detail);

/* Checks a Mach number and a dynamic pressure against the limits of the caller. */
int32_t rm_edl_parachute_within_deployment_limits(double mach, double dynamic_pressure_pa, const rm_edl_deployment_limits_t *limits, rm_edl_limit_check_t *out, rm_edl_detail_t *detail);

/* Drift over `count` layers: heights in m, descent rates in m/s, wind east and north in m/s (four arrays of `count` doubles). */
int32_t rm_edl_parachute_wind_drift(const double *layer_heights_m, const double *descent_rates_m_per_s, const double *wind_east_m_per_s, const double *wind_north_m_per_s, size_t count, rm_edl_wind_drift_t *out, rm_edl_detail_t *detail);

/* Ellipse of `k` standard deviations of a 2 by 2 covariance in m^2: `covariance_m2` has 4 doubles, row by row. */
int32_t rm_edl_parachute_landing_ellipse(const double *covariance_m2, double k, rm_edl_landing_ellipse_t *out, rm_edl_detail_t *detail);

/* `entry::ballistic_coefficient_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_entry_ballistic_coefficient_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `entry::ballistic_coefficient_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_entry_ballistic_coefficient_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `entry::ballistic_entry_speed_u`: `inputs` has 5 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_entry_ballistic_entry_speed_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `entry::ballistic_entry_speed_propagate`: `values` and `std_devs` have 5 doubles; `correlation` has 25 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (5 doubles). */
int32_t rm_edl_entry_ballistic_entry_speed_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `entry::ballistic_peak_deceleration_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_entry_ballistic_peak_deceleration_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `entry::ballistic_peak_deceleration_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_entry_ballistic_peak_deceleration_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `entry::ballistic_peak_deceleration_g_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_entry_ballistic_peak_deceleration_g_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `entry::ballistic_peak_deceleration_g_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_entry_ballistic_peak_deceleration_g_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `entry::ballistic_peak_density_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_entry_ballistic_peak_density_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `entry::ballistic_peak_density_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_entry_ballistic_peak_density_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `entry::ballistic_peak_speed_u`: `inputs` has 1 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_entry_ballistic_peak_speed_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `entry::ballistic_peak_speed_propagate`: `values` and `std_devs` have 1 doubles; `correlation` has 1 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (1 doubles). */
int32_t rm_edl_entry_ballistic_peak_speed_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `entry::glide_speed_u`: `inputs` has 6 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_entry_glide_speed_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `entry::glide_speed_propagate`: `values` and `std_devs` have 6 doubles; `correlation` has 36 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (6 doubles). */
int32_t rm_edl_entry_glide_speed_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `entry::glide_range_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_entry_glide_range_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `entry::glide_range_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_entry_glide_range_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::convective_heat_flux_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_convective_heat_flux_u(const uint8_t *set_key, size_t set_key_len, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::convective_heat_flux_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_heating_convective_heat_flux_propagate(const uint8_t *set_key, size_t set_key_len, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::convective_heat_flux_enthalpy_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_convective_heat_flux_enthalpy_u(const uint8_t *set_key, size_t set_key_len, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::convective_heat_flux_enthalpy_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_heating_convective_heat_flux_enthalpy_propagate(const uint8_t *set_key, size_t set_key_len, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::fay_riddell_heat_flux_u`: `inputs` has 10 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_fay_riddell_heat_flux_u(const uint8_t *set_key, size_t set_key_len, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::fay_riddell_heat_flux_propagate`: `values` and `std_devs` have 10 doubles; `correlation` has 100 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (10 doubles). */
int32_t rm_edl_heating_fay_riddell_heat_flux_propagate(const uint8_t *set_key, size_t set_key_len, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::radiative_equilibrium_temperature_u`: `inputs` has 2 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_radiative_equilibrium_temperature_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::radiative_equilibrium_temperature_propagate`: `values` and `std_devs` have 2 doubles; `correlation` has 4 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (2 doubles). */
int32_t rm_edl_heating_radiative_equilibrium_temperature_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::newtonian_velocity_gradient_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_newtonian_velocity_gradient_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::newtonian_velocity_gradient_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_heating_newtonian_velocity_gradient_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::radiative_heat_flux_venus_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_radiative_heat_flux_venus_u(const uint8_t *set_key, size_t set_key_len, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::radiative_heat_flux_venus_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_heating_radiative_heat_flux_venus_propagate(const uint8_t *set_key, size_t set_key_len, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::ablated_mass_per_area_u`: `inputs` has 2 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_ablated_mass_per_area_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::ablated_mass_per_area_propagate`: `values` and `std_devs` have 2 doubles; `correlation` has 4 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (2 doubles). */
int32_t rm_edl_heating_ablated_mass_per_area_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::recession_depth_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_recession_depth_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::recession_depth_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_heating_recession_depth_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `heating::shock_standoff_ratio_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_heating_shock_standoff_ratio_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `heating::shock_standoff_ratio_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_heating_shock_standoff_ratio_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `parachute::descent_rate_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_parachute_descent_rate_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `parachute::descent_rate_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_parachute_descent_rate_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `parachute::drag_area_for_rate_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_parachute_drag_area_for_rate_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `parachute::drag_area_for_rate_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_parachute_drag_area_for_rate_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `parachute::canopy_diameter_u`: `inputs` has 2 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_parachute_canopy_diameter_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `parachute::canopy_diameter_propagate`: `values` and `std_devs` have 2 doubles; `correlation` has 4 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (2 doubles). */
int32_t rm_edl_parachute_canopy_diameter_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `parachute::filling_time_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_parachute_filling_time_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `parachute::filling_time_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_parachute_filling_time_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `parachute::opening_load_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_parachute_opening_load_u(const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `parachute::opening_load_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_parachute_opening_load_propagate(const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `parachute::opening_load_g_u`: `inputs` has 5 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_parachute_opening_load_g_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `parachute::opening_load_g_propagate`: `values` and `std_devs` have 5 doubles; `correlation` has 25 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (5 doubles). */
int32_t rm_edl_parachute_opening_load_g_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `plasma::ionization_fraction_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_plasma_ionization_fraction_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `plasma::ionization_fraction_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_plasma_ionization_fraction_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `plasma::electron_density_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_plasma_electron_density_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `plasma::electron_density_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_plasma_electron_density_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `plasma::plasma_frequency_u`: `inputs` has 1 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_plasma_plasma_frequency_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `plasma::plasma_frequency_propagate`: `values` and `std_devs` have 1 doubles; `correlation` has 1 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (1 doubles). */
int32_t rm_edl_plasma_plasma_frequency_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `plasma::critical_electron_density_u`: `inputs` has 1 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_plasma_critical_electron_density_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `plasma::critical_electron_density_propagate`: `values` and `std_devs` have 1 doubles; `correlation` has 1 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (1 doubles). */
int32_t rm_edl_plasma_critical_electron_density_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `plasma::debye_length_u`: `inputs` has 2 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_plasma_debye_length_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `plasma::debye_length_propagate`: `values` and `std_devs` have 2 doubles; `correlation` has 4 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (2 doubles). */
int32_t rm_edl_plasma_debye_length_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `plasma::plasma_attenuation_db_per_m_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_plasma_plasma_attenuation_db_per_m_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `plasma::plasma_attenuation_db_per_m_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (3 doubles). */
int32_t rm_edl_plasma_plasma_attenuation_db_per_m_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `plasma::layer_attenuation_db_u`: `inputs` has 4 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes one result to `out`; a warning is a field of the result. */
int32_t rm_edl_plasma_layer_attenuation_db_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `plasma::layer_attenuation_db_propagate`: `values` and `std_devs` have 4 doubles; `correlation` has 16 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (4 doubles). */
int32_t rm_edl_plasma_layer_attenuation_db_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* `plasma::plasma_refractive_index_u`: `inputs` has 3 `RmEdlMeasured` (value and standard deviation), in the order of the plain call. Writes two results (real, imaginary) to `out`; a warning is a field of the result. */
int32_t rm_edl_plasma_plasma_refractive_index_u(const rm_edl_settings *settings, const rm_edl_measured_t *inputs, rm_edl_uncertain_t *out, rm_edl_detail_t *detail);

/* `plasma::plasma_refractive_index_propagate`: `values` and `std_devs` have 3 doubles; `correlation` has 9 doubles row by row, or is null for no correlation. Writes the result to `out` and the gradient to `gradient` (6 doubles, first the real part). */
int32_t rm_edl_plasma_plasma_refractive_index_propagate(const rm_edl_settings *settings, const double *values, const double *std_devs, const double *correlation, rm_edl_uncertain_t *out, double *gradient, rm_edl_detail_t *detail);

/* Ballistic entry speed in m/s at the density of each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. */
int32_t rm_edl_entry_ballistic_entry_speed_batch(const double *entry_speed_m_per_s, const double *entry_angle_rad, const double *density_kg_per_m3, const double *scale_height_m, const double *ballistic_coefficient_kg_per_m2, size_t len, double *out, size_t out_len, size_t *bad_index, rm_edl_detail_t *detail);

/* Stagnation-point convective heat flux in W/m^2 for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. */
int32_t rm_edl_heating_convective_heat_flux_batch(const uint8_t *set_key, size_t set_key_len, const double *density_kg_per_m3, const double *speed_m_per_s, const double *nose_radius_m, size_t len, double *out, size_t out_len, size_t *bad_index, rm_edl_detail_t *detail);

/* Plasma attenuation in dB/m for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. */
int32_t rm_edl_plasma_plasma_attenuation_db_per_m_batch(const rm_edl_settings *settings, const double *electron_density_per_m3, const double *frequency_hz, const double *collision_frequency_hz, size_t len, double *out, size_t out_len, size_t *bad_index, rm_edl_detail_t *detail);

/* Plasma frequency in Hz for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. */
int32_t rm_edl_plasma_plasma_frequency_batch(const rm_edl_settings *settings, const double *electron_density_per_m3, size_t len, double *out, size_t out_len, size_t *bad_index, rm_edl_detail_t *detail);

/* Steady descent rate in m/s for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. */
int32_t rm_edl_parachute_descent_rate_batch(const double *mass_kg, const double *gravity_m_per_s2, const double *density_kg_per_m3, const double *drag_area_m2, size_t len, double *out, size_t out_len, size_t *bad_index, rm_edl_detail_t *detail);

/* Drag area in m^2 for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. */
int32_t rm_edl_parachute_drag_area_for_rate_batch(const double *mass_kg, const double *gravity_m_per_s2, const double *density_kg_per_m3, const double *rate_m_per_s, size_t len, double *out, size_t out_len, size_t *bad_index, rm_edl_detail_t *detail);

/* Nominal canopy diameter in m for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. */
int32_t rm_edl_parachute_canopy_diameter_batch(const double *drag_area_m2, const double *drag_coefficient, size_t len, double *out, size_t out_len, size_t *bad_index, rm_edl_detail_t *detail);

/* Filling time in s for each element. Inputs are `len` doubles each, in the order of the plain call; `out` has `out_len` = `len` doubles. */
int32_t rm_edl_parachute_filling_time_batch(const double *fill_constant, const double *nominal_diameter_m, const double *speed_m_per_s, size_t len, double *out, size_t out_len, size_t *bad_index, rm_edl_detail_t *detail);

#ifdef __cplusplus
}
#endif

#endif
