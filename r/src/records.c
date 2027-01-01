/* Marshalling for calls with records, arrays of species names, or logical results. */
#include <string.h>
#include "edl.h"

SEXP edl_record(SEXP name, SEXP ptr, SEXP args)
{
    const char *fn = CHAR(STRING_ELT(name, 0));
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = 0;
    double values[5] = {0};
    const char *names[6] = {"", "", "", "", "", ""};
    int count = 0;
    int logical = 0;
    if (strcmp(fn, "settings_validate") == 0) {
        st = rm_edl_settings_validate(edl_settings_of(ptr), &d);
        return st ? edl_error(st, &d, 0) : ScalarLogical(1);
    } else if (strcmp(fn, "is_blacked_out") == 0) {
        int32_t flag = 0;
        st = rm_edl_plasma_is_blacked_out_with(edl_settings_of(ptr),
            REAL(VECTOR_ELT(args, 0))[0], REAL(VECTOR_ELT(args, 1))[0], &flag, &d);
        return st ? edl_error(st, &d, 0) : ScalarLogical(flag);
    } else if (strcmp(fn, "mixture_coefficient") == 0) {
        SEXP keys = VECTOR_ELT(args, 0);
        size_t n = (size_t)XLENGTH(keys);
        const uint8_t **texts = (const uint8_t **)R_alloc(n, sizeof(*texts));
        size_t *lengths = (size_t *)R_alloc(n, sizeof(*lengths));
        for (size_t i = 0; i < n; i++) {
            texts[i] = (const uint8_t *)CHAR(STRING_ELT(keys, i));
            lengths[i] = (size_t)LENGTH(STRING_ELT(keys, i));
        }
        rm_edl_measured_t out;
        st = rm_edl_heating_mixture_coefficient(texts, lengths,
            REAL(VECTOR_ELT(args, 1)), n, &out, &d);
        if (!st) { values[0] = out.value; values[1] = out.std_dev; }
        names[0] = "value"; names[1] = "std_dev"; count = 2;
    } else if (strcmp(fn, "within_deployment_limits") == 0) {
        const double *v = REAL(VECTOR_ELT(args, 2));
        rm_edl_deployment_limits_t limits = {v[0], v[1], v[2], v[3]};
        rm_edl_limit_check_t out;
        st = rm_edl_parachute_within_deployment_limits(REAL(VECTOR_ELT(args, 0))[0],
            REAL(VECTOR_ELT(args, 1))[0], &limits, &out, &d);
        if (!st) {
            values[0] = out.mach_min; values[1] = out.mach_max;
            values[2] = out.dynamic_pressure_min; values[3] = out.dynamic_pressure_max;
            values[4] = out.all;
        }
        names[0] = "mach_min"; names[1] = "mach_max";
        names[2] = "dynamic_pressure_min"; names[3] = "dynamic_pressure_max";
        names[4] = "all"; count = 5; logical = 1;
    } else if (strcmp(fn, "wind_drift") == 0) {
        rm_edl_wind_drift_t out;
        st = rm_edl_parachute_wind_drift(REAL(VECTOR_ELT(args, 0)), REAL(VECTOR_ELT(args, 1)),
            REAL(VECTOR_ELT(args, 2)), REAL(VECTOR_ELT(args, 3)),
            (size_t)XLENGTH(VECTOR_ELT(args, 0)), &out, &d);
        if (!st) { values[0] = out.east_m; values[1] = out.north_m; values[2] = out.time_s; }
        names[0] = "east_m"; names[1] = "north_m"; names[2] = "time_s"; count = 3;
    } else if (strcmp(fn, "landing_ellipse") == 0) {
        rm_edl_landing_ellipse_t out;
        st = rm_edl_parachute_landing_ellipse(REAL(VECTOR_ELT(args, 0)),
            REAL(VECTOR_ELT(args, 1))[0], &out, &d);
        if (!st) {
            values[0] = out.major_m; values[1] = out.minor_m;
            values[2] = out.angle_rad; values[3] = out.share_inside;
        }
        names[0] = "major_m"; names[1] = "minor_m";
        names[2] = "angle_rad"; names[3] = "share_inside"; count = 4;
    } else {
        error("unknown record call");
    }
    if (st) return edl_error(st, &d, 0);
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    for (int i = 0; i < count; i++) {
        SET_VECTOR_ELT(out, i, logical ? ScalarLogical((int)values[i]) : ScalarReal(values[i]));
    }
    UNPROTECT(1);
    return out;
}
