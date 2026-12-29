/* C99 smoke test of the C interface: settings, config text, errors and null pointers. */
#include <stdio.h>
#include <string.h>
#include "ricemath_edl.h"

#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)
#define S(x) ((const uint8_t *)(x)), strlen(x)

int main(void) {
  double block[64];
  rm_edl_settings *s = (rm_edl_settings *)block;
  rm_edl_detail_t d;
  rm_edl_measured_t m;
  size_t n = 0, applied = 0;
  uint64_t fp0 = 0, fp1 = 0;
  char text[16384];

  CHECK(rm_edl_settings_size() <= sizeof block);
  CHECK(rm_edl_settings_align() <= sizeof(double));
  CHECK(rm_edl_settings_default(NULL, &d) == RM_EDL_NULL_POINTER);
  CHECK(rm_edl_settings_default(s, &d) == RM_EDL_OK);
  CHECK(rm_edl_settings_get(s, S("constants.speed_of_light"), &m, &d) == RM_EDL_OK);
  CHECK(m.value == 299792458.0 && m.std_dev == 0.0);
  CHECK(rm_edl_settings_fingerprint(s, &fp0, &d) == RM_EDL_OK);

  CHECK(rm_edl_settings_apply_yaml(s, S("edl:\n  constants.speed_of_light: 3e8\n"), &applied, &d) == RM_EDL_OK);
  CHECK(applied == 1);
  CHECK(rm_edl_settings_get(s, S("constants.speed_of_light"), &m, &d) == RM_EDL_OK);
  CHECK(m.value == 3e8);
  CHECK(rm_edl_settings_fingerprint(s, &fp1, &d) == RM_EDL_OK);
  CHECK(fp0 != fp1);

  CHECK(rm_edl_settings_apply_yaml(s, S("edl:\n  nope: 1\n"), &applied, &d) == RM_EDL_CONFIG_UNKNOWN_KEY);
  CHECK(d.kind == RM_EDL_CONFIG_UNKNOWN_KEY && d.line == 2);
  CHECK(rm_edl_settings_set_fraction(s, S("constants.parsec"), 1, 0, &d) == RM_EDL_CONFIG_BAD_NUMBER);
  CHECK(rm_edl_settings_set(s, S("constants.parsec"), 3e16, 1e12, &d) == RM_EDL_OK);
  CHECK(rm_edl_settings_set_named(s, S("constants"), S("codata2022_iau2015"), &d) == RM_EDL_OK);
  CHECK(rm_edl_settings_validate(s, &d) == RM_EDL_OK);

  CHECK(rm_edl_settings_yaml(s, NULL, 0, &n, &d) == RM_EDL_OK);
  CHECK(n > 0 && n < sizeof text);
  CHECK(rm_edl_settings_yaml(s, (uint8_t *)text, sizeof text, &n, &d) == RM_EDL_OK);
  CHECK(strncmp(text, "edl:\n", 5) == 0);

  CHECK(rm_edl_settings_info_count() > 0);
  {
    rm_edl_setting_info_t info;
    CHECK(rm_edl_settings_info(0, &info, &d) == RM_EDL_OK);
    CHECK(info.key_len > 0);
    CHECK(rm_edl_settings_info(rm_edl_settings_info_count(), &info, NULL) == RM_EDL_BAD_ARGUMENT);
  }
  CHECK(rm_edl_settings_validate(NULL, NULL) == RM_EDL_NULL_POINTER);
  /* Module heating: each function once, then a wrong set key and a changed setting. */
  {
    double q = 0, t0 = 0, t1 = 0;
    const char *air = "tr_r376_air";
    const char *keys[2] = {"tr_r376_co2", "tr_r376_n2"};
    const uint8_t *kp[2] = {(const uint8_t *)keys[0], (const uint8_t *)keys[1]};
    size_t kl[2] = {11, 10};
    double fr[2] = {0.3, 0.7};
    CHECK(rm_edl_heating_convective_heat_flux(2e-3, 6000.0, 0.8, S(air), &q, &d) == RM_EDL_OK && q > 0);
    CHECK(rm_edl_heating_convective_heat_flux(2e-3, 6000.0, 0.8, S("nope"), &q, &d) == RM_EDL_CONFIG_UNKNOWN_SET);
    CHECK(rm_edl_heating_convective_heat_flux_enthalpy(1e5, 0.8, 1.8e7, 0.0, S(air), &q, &d) == RM_EDL_OK && q > 0);
    CHECK(rm_edl_heating_mixture_coefficient(kp, kl, fr, 2, &m, &d) == RM_EDL_OK && m.value > 0);
    CHECK(rm_edl_heating_newtonian_velocity_gradient(0.8, 2e5, 1e3, 0.1, &q, &d) == RM_EDL_OK && q > 0);
    CHECK(rm_edl_heating_fay_riddell_heat_flux(0.01, 1e-4, 1.0, 1e-4, 2e7, 1e6, 1e7, 0.71, 1.4, 5000.0, &q, &d) == RM_EDL_OK && q > 0);
    CHECK(rm_edl_heating_fay_riddell_heat_flux_with(S("fay_riddell_1958"), 0.01, 1e-4, 1.0, 1e-4, 2e7, 1e6, 1e7, 0.71, 1.4, 5000.0, &q, &d) == RM_EDL_OK);
    CHECK(rm_edl_heating_radiative_heat_flux_venus(2e-3, 11000.0, 0.5, &q, &d) == RM_EDL_OK && q > 0);
    CHECK(rm_edl_heating_radiative_heat_flux_venus(2e-3, 13000.0, 0.5, &q, &d) != RM_EDL_OK);
    CHECK(rm_edl_heating_radiative_heat_flux_venus_with(S("nope"), 2e-3, 11000.0, 0.5, &q, &d) == RM_EDL_CONFIG_UNKNOWN_SET);
    CHECK(rm_edl_settings_default(s, &d) == RM_EDL_OK);
    CHECK(rm_edl_heating_radiative_equilibrium_temperature(1e6, 0.85, &t0, &d) == RM_EDL_OK);
    CHECK(rm_edl_heating_radiative_equilibrium_temperature_with(s, 1e6, 0.85, &t1, &d) == RM_EDL_OK && t0 == t1);
    CHECK(rm_edl_settings_set(s, S("constants.stefan_boltzmann_constant"), 1e-7, 0.0, &d) == RM_EDL_OK);
    CHECK(rm_edl_heating_radiative_equilibrium_temperature_with(s, 1e6, 0.85, &t1, &d) == RM_EDL_OK && t0 != t1);
    CHECK(rm_edl_heating_ablated_mass_per_area(1e7, 2e6, &q, &d) == RM_EDL_OK && q == 5.0);
    CHECK(rm_edl_heating_recession_depth(1e7, 2e6, 1000.0, &q, &d) == RM_EDL_OK && q > 0);
    CHECK(rm_edl_heating_shock_standoff_ratio(2.0, 0.78, 1.0, &q, &d) == RM_EDL_OK && q > 0);
    CHECK(rm_edl_heating_shock_standoff_ratio(0.5, 0.78, 1.0, &q, &d) != RM_EDL_OK);
  }
  /* Modules plasma and parachute: each function once, one invalid input, one changed setting. */
  {
    double a = 0, b = 0, c = 0;
    int32_t flag = -1;
    double h[2] = {100.0, 200.0}, v[2] = {5.0, 6.0}, we[2] = {1.0, 2.0}, wn[2] = {0.0, -1.0};
    double cov[4] = {4.0, 0.0, 0.0, 1.0};
    rm_edl_deployment_limits_t lim = {0.5, 2.2, 300.0, 800.0};
    rm_edl_limit_check_t lc;
    rm_edl_wind_drift_t wd;
    rm_edl_landing_ellipse_t le;
    CHECK(rm_edl_settings_default(s, &d) == RM_EDL_OK);
    CHECK(rm_edl_plasma_ionization_fraction(8000.0, 1e4, 14.534, 2.25, &a, &d) == RM_EDL_OK && a > 0 && a < 1);
    CHECK(rm_edl_plasma_ionization_fraction(-1.0, 1e4, 14.534, 2.25, &b, &d) != RM_EDL_OK);
    CHECK(rm_edl_plasma_ionization_fraction_with(s, 8000.0, 1e4, 14.534, 2.25, &b, &d) == RM_EDL_OK && a == b);
    CHECK(rm_edl_plasma_electron_density(8000.0, 1e4, 14.534, 2.25, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_plasma_electron_density_with(s, 8000.0, 1e4, -1.0, 2.25, &a, &d) != RM_EDL_OK);
    CHECK(rm_edl_plasma_plasma_frequency(1e17, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_plasma_plasma_frequency(-1.0, &b, &d) != RM_EDL_OK);
    CHECK(rm_edl_plasma_plasma_frequency_with(s, 1e17, &b, &d) == RM_EDL_OK && a == b);
    CHECK(rm_edl_settings_set(s, S("constants.elementary_charge"), 1.7e-19, 0.0, &d) == RM_EDL_OK);
    CHECK(rm_edl_plasma_plasma_frequency_with(s, 1e17, &b, &d) == RM_EDL_OK && a != b);
    CHECK(rm_edl_settings_default(s, &d) == RM_EDL_OK);
    CHECK(rm_edl_plasma_critical_electron_density(1575.42e6, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_plasma_critical_electron_density_with(s, 0.0, &a, &d) != RM_EDL_OK);
    CHECK(rm_edl_plasma_debye_length(6000.0, 1e18, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_plasma_debye_length_with(s, 6000.0, 0.0, &a, &d) != RM_EDL_OK);
    CHECK(rm_edl_plasma_plasma_attenuation_db_per_m(1e17, 2.2875e9, 1e9, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_plasma_plasma_attenuation_db_per_m_with(s, 1e17, 0.0, 1e9, &a, &d) != RM_EDL_OK);
    CHECK(rm_edl_plasma_layer_attenuation_db(1e17, 2.2875e9, 1e9, 0.1, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_plasma_layer_attenuation_db_with(s, 1e17, 2.2875e9, 1e9, -0.1, &a, &d) != RM_EDL_OK);
    CHECK(rm_edl_plasma_plasma_refractive_index(1e17, 2.2875e9, 1e9, &a, &b, &d) == RM_EDL_OK && a > 0 && b < 0);
    CHECK(rm_edl_plasma_plasma_refractive_index_with(s, 1e17, 0.0, 1e9, &a, &b, &d) != RM_EDL_OK);
    CHECK(rm_edl_plasma_is_blacked_out(1e17, 1575.42e6, &flag, &d) == RM_EDL_OK && flag == 1);
    CHECK(rm_edl_plasma_is_blacked_out_with(s, 1e15, 1575.42e6, &flag, &d) == RM_EDL_OK && flag == 0);
    CHECK(rm_edl_plasma_is_blacked_out(1e17, 0.0, &flag, &d) != RM_EDL_OK);

    CHECK(rm_edl_parachute_descent_rate(100.0, 9.80665, 1.225, 40.0, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_parachute_descent_rate(0.0, 9.80665, 1.225, 40.0, &a, &d) != RM_EDL_OK);
    CHECK(rm_edl_parachute_drag_area_for_rate(100.0, 9.80665, 1.225, 6.3267, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_parachute_canopy_diameter(40.0, 0.8, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_parachute_canopy_diameter(40.0, 0.0, &a, &d) != RM_EDL_OK);
    CHECK(rm_edl_parachute_filling_time(8.0, 10.0, 50.0, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_parachute_opening_load(2e3, 40.0, 1.5, 0.5, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_parachute_opening_load_g(2e3, 40.0, 1.5, 0.5, 100.0, &a, &d) == RM_EDL_OK && a > 0);
    CHECK(rm_edl_parachute_opening_load_g_with(s, 2e3, 40.0, 1.5, 0.5, 100.0, &b, &d) == RM_EDL_OK && a == b);
    CHECK(rm_edl_settings_set(s, S("standard_gravity"), 9.0, 0.0, &d) == RM_EDL_OK);
    CHECK(rm_edl_parachute_opening_load_g_with(s, 2e3, 40.0, 1.5, 0.5, 100.0, &c, &d) == RM_EDL_OK && c != b);
    CHECK(rm_edl_parachute_within_deployment_limits(1.0, 500.0, &lim, &lc, &d) == RM_EDL_OK && lc.all == 1);
    CHECK(rm_edl_parachute_within_deployment_limits(3.0, 500.0, &lim, &lc, &d) == RM_EDL_OK && lc.all == 0 && lc.mach_max == 0);
    CHECK(rm_edl_parachute_within_deployment_limits(1.0, 500.0, NULL, &lc, &d) == RM_EDL_NULL_POINTER);
    CHECK(rm_edl_parachute_wind_drift(h, v, we, wn, 2, &wd, &d) == RM_EDL_OK && wd.time_s > 0);
    CHECK(rm_edl_parachute_wind_drift(h, v, we, wn, 0, &wd, &d) != RM_EDL_OK);
    CHECK(rm_edl_parachute_landing_ellipse(cov, 1.0, &le, &d) == RM_EDL_OK && le.major_m == 2.0 && le.minor_m == 1.0);
    CHECK(rm_edl_parachute_landing_ellipse(cov, 0.0, &le, &d) != RM_EDL_OK);
  }
  puts("smoke ok");
  return 0;
}
