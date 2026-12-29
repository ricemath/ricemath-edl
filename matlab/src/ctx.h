/* Shared types of the MEX gateway and the generated table (matlab/generated/table.c). */
#ifndef RM_MATLAB_CTX_H
#define RM_MATLAB_CTX_H
#include <stddef.h>
#include <stdint.h>
#include "../../capi/include/ricemath_edl.h"

typedef struct {
    double v[16], e[16], grad[64], o[4];
    rm_edl_measured_t m[16];
    rm_edl_uncertain_t u[2];
    const double *corr;
    const char *key;
    size_t key_len;
    const rm_edl_settings *settings;
    rm_edl_detail_t d;
} rm_ctx;

typedef int (*rm_call)(rm_ctx *);

typedef struct {
    const char *name;
    int nin, nout, needs_key;
    const char *default_key;
    rm_call plain, u, prop;
} rm_fn;

extern const rm_fn RM_FNS[]; /* ends with an entry whose name is 0 */
#endif
