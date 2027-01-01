/* Shared declarations of the C code of the R package ricemathedl. */
#ifndef EDL_R_H
#define EDL_R_H

#include <R.h>
#include <Rinternals.h>
#include <stddef.h>
#include <stdint.h>

#include "ricemath_edl.h"

typedef int (*edl_plain_fn)(const rm_edl_settings *, const uint8_t *, size_t, const double *,
                            double *, rm_edl_detail_t *);
typedef int (*edl_unc_fn)(const rm_edl_settings *, const uint8_t *, size_t,
                          const rm_edl_measured_t *, rm_edl_uncertain_t *, rm_edl_detail_t *);

typedef int (*edl_prop_fn)(const rm_edl_settings *, const uint8_t *, size_t,
                           const double *, const double *, const double *,
                           rm_edl_uncertain_t *, double *, rm_edl_detail_t *);

/* One function of the table in table.c (written by tools/gen_r.py). */
typedef struct {
    const char *name;
    int nin;
    int nout;
    int has_key;
    int has_settings;
    const char *default_key;
    edl_plain_fn plain_no_key;
    edl_plain_fn plain_key;
    edl_unc_fn uncertain;
    edl_prop_fn propagate;
} edl_function;

extern const edl_function edl_functions[];
extern const int edl_function_count;

rm_edl_settings *edl_settings_of(SEXP ptr);
SEXP edl_error(int status, const rm_edl_detail_t *detail, R_xlen_t index);

SEXP edl_call(SEXP name, SEXP settings, SEXP key, SEXP vals, SEXP sds, SEXP correlation);
SEXP edl_record(SEXP name, SEXP ptr, SEXP args);
SEXP edl_settings_new(void);
SEXP edl_settings_copy(SEXP ptr);
SEXP edl_settings_get(SEXP ptr, SEXP key);
SEXP edl_settings_set(SEXP ptr, SEXP key, SEXP value, SEXP sd);
SEXP edl_settings_set_fraction(SEXP ptr, SEXP key, SEXP num, SEXP den);
SEXP edl_settings_set_named(SEXP ptr, SEXP key, SEXP set_key);
SEXP edl_settings_apply_yaml(SEXP ptr, SEXP text);
SEXP edl_settings_apply_env_text(SEXP ptr, SEXP text);
SEXP edl_settings_apply_env_var(SEXP ptr, SEXP name, SEXP value);
SEXP edl_settings_yaml(SEXP ptr);
SEXP edl_settings_fingerprint(SEXP ptr);
SEXP edl_settings_info(void);

#endif
