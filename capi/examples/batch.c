/* Complete example of the C interface: a settings block from a .yml text and two batch calls.
   Build: see docs/c-api.md. The gate compares the output with capi/examples/batch.expected. */
#include <stdio.h>
#include <string.h>
#include "ricemath_edl.h"

#define N 4
#define S(x) ((const uint8_t *)(x)), strlen(x)

static int fail(const char *what, int status, const rm_edl_detail_t *d) {
  printf("%s failed: status %d, argument %.*s, reason %.*s\n", what, status,
         (int)d->argument_len, (const char *)d->argument, (int)d->reason_len, (const char *)d->reason);
  return 1;
}

int main(void) {
  double block[64]; /* rm_edl_settings_size() bytes, aligned to rm_edl_settings_align() */
  rm_edl_settings *s = (rm_edl_settings *)block;
  rm_edl_detail_t d;
  size_t applied = 0, bad = 0, i;
  int st;
  const double mass[N] = {100.0, 200.0, 300.0, -1.0};
  const double gravity[N] = {9.80665, 9.80665, 9.80665, 9.80665};
  const double density[N] = {1.225, 1.225, 1.225, 1.225};
  const double drag_area[N] = {40.0, 40.0, 40.0, 40.0};
  const double electron_density[N] = {1e16, 1e17, 1e18, 1e19};
  double rate[N], freq[N];

  if (rm_edl_settings_size() > sizeof block || rm_edl_settings_align() > sizeof(double)) return 1;
  st = rm_edl_settings_default(s, &d);
  if (st != RM_EDL_OK) return fail("default", st, &d);
  st = rm_edl_settings_apply_yaml(s, S("edl:\n  constants.speed_of_light: 299792458\n"), &applied, &d);
  if (st != RM_EDL_OK) return fail("apply_yaml", st, &d);
  printf("settings keys applied: %zu\n", applied);

  /* Plain batch call: the status 0 means that each element is valid. */
  st = rm_edl_plasma_plasma_frequency_batch(s, electron_density, N, freq, N, NULL, &d);
  if (st != RM_EDL_OK) return fail("plasma_frequency_batch", st, &d);
  for (i = 0; i < N; i++) printf("plasma frequency %.3e 1/m^3 -> %.6e Hz\n", electron_density[i], freq[i]);

  /* Element 3 has a negative mass: its result is NaN, the status names the error, bad is its index. */
  st = rm_edl_parachute_descent_rate_batch(mass, gravity, density, drag_area, N, rate, N, &bad, &d);
  printf("descent rate status %d (out of range is %d), first bad index %zu\n", st, RM_EDL_OUT_OF_RANGE, bad);
  for (i = 0; i < 3; i++) printf("mass %.0f kg -> %.6f m/s\n", mass[i], rate[i]);

  /* A result buffer of the wrong length: the status is RM_EDL_LENGTH_MISMATCH and rate is unchanged. */
  st = rm_edl_parachute_descent_rate_batch(mass, gravity, density, drag_area, N, rate, N - 1, NULL, &d);
  printf("short buffer status %d (length mismatch is %d)\n", st, RM_EDL_LENGTH_MISMATCH);
  return 0;
}
