/* The loop of a function call over R vectors: plain form or form with standard deviations. */
#include <string.h>

#include "edl.h"

static SEXP text_of(const uint8_t *p, size_t n)
{
    return mkCharLenCE(p ? (const char *)p : "", p ? (int)n : 0, CE_UTF8);
}

SEXP edl_error(int status, const rm_edl_detail_t *d, R_xlen_t index)
{
    const char *names[] = {"status", "argument", "reason", "line", "start", "end", "index", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, ScalarInteger(status));
    SET_VECTOR_ELT(out, 1, ScalarString(text_of(d->argument, d->argument_len)));
    SET_VECTOR_ELT(out, 2, ScalarString(text_of(d->reason, d->reason_len)));
    SET_VECTOR_ELT(out, 3, ScalarInteger((int)d->line));
    SET_VECTOR_ELT(out, 4, ScalarInteger((int)d->start));
    SET_VECTOR_ELT(out, 5, ScalarInteger((int)d->end));
    SET_VECTOR_ELT(out, 6, ScalarInteger((int)index));
    SEXP cls = PROTECT(mkString("edl_c_error"));
    setAttrib(out, R_ClassSymbol, cls);
    UNPROTECT(2);
    return out;
}

static const uint8_t *bytes_of(SEXP s, size_t *len)
{
    *len = 0;
    if (s == R_NilValue || LENGTH(s) < 1 || STRING_ELT(s, 0) == NA_STRING) {
        return NULL;
    }
    *len = (size_t)LENGTH(STRING_ELT(s, 0));
    return (const uint8_t *)CHAR(STRING_ELT(s, 0));
}

static const edl_function *find(const char *name)
{
    for (int i = 0; i < edl_function_count; i++) {
        if (strcmp(edl_functions[i].name, name) == 0) {
            return &edl_functions[i];
        }
    }
    return NULL;
}

/* name: text; settings: external pointer or NULL; key: text or NULL; vals: list of nin double
   vectors, all of length 1 or n; sds: NULL (plain call) or a list of nin double vectors. */
SEXP edl_call(SEXP name, SEXP settings, SEXP key, SEXP vals, SEXP sds, SEXP correlation)
{
    const edl_function *f = find(CHAR(STRING_ELT(name, 0)));
    if (f == NULL) {
        error("unknown function");
    }
    const int nin = f->nin;
    const int nout = f->nout;
    const int unc = sds != R_NilValue;
    R_xlen_t n = 1;
    for (int j = 0; j < nin; j++) {
        R_xlen_t len = XLENGTH(VECTOR_ELT(vals, j));
        if (len == 0) {
            n = 0;
            break;
        }
        if (len > n) {
            n = len;
        }
        if (unc) {
            len = XLENGTH(VECTOR_ELT(sds, j));
            if (len == 0) { n = 0; break; }
            if (len > n) n = len;
        }
    }
    const rm_edl_settings *s = f->has_settings ? edl_settings_of(settings) : NULL;
    size_t kl = 0;
    const uint8_t *k = bytes_of(key, &kl);
    int given = k != NULL;
    if (!given && f->default_key != NULL) {
        k = (const uint8_t *)f->default_key;
        kl = strlen(f->default_key);
    }
    edl_plain_fn plain = given ? f->plain_key : f->plain_no_key;
    int use_plain = !unc && plain != NULL;

    SEXP value = PROTECT(allocVector(VECSXP, nout));
    SEXP sd = PROTECT(allocVector(VECSXP, unc ? nout : 0));
    SEXP wk = PROTECT(allocVector(VECSXP, unc ? nout : 0));
    SEXP wi = PROTECT(allocVector(VECSXP, unc ? nout : 0));
    for (int o = 0; o < nout; o++) {
        SET_VECTOR_ELT(value, o, allocVector(REALSXP, n));
        if (unc) {
            SET_VECTOR_ELT(sd, o, allocVector(REALSXP, n));
            SET_VECTOR_ELT(wk, o, allocVector(INTSXP, n));
            SET_VECTOR_ELT(wi, o, allocVector(STRSXP, n));
        }
    }
    const int prop = correlation != R_NilValue;
    if (prop && (f->propagate == NULL || !unc || TYPEOF(correlation) != REALSXP ||
                 XLENGTH(correlation) != nin * nin)) {
        error("invalid propagation arguments");
    }
    SEXP gradients = PROTECT(allocVector(VECSXP, prop ? nout : 0));
    for (int o = 0; prop && o < nout; o++) {
        SET_VECTOR_ELT(gradients, o, allocMatrix(REALSXP, (int)n, nin));
    }
    double *gradient = (double *)R_alloc((size_t)(nin * nout), sizeof(double));
    double *input_sd = (double *)R_alloc((size_t)nin, sizeof(double));
    double *x = (double *)R_alloc((size_t)nin, sizeof(double));
    double *res = (double *)R_alloc((size_t)nout, sizeof(double));
    rm_edl_measured_t *in = (rm_edl_measured_t *)R_alloc((size_t)nin, sizeof(*in));
    rm_edl_uncertain_t *out = (rm_edl_uncertain_t *)R_alloc((size_t)nout, sizeof(*out));
    for (R_xlen_t i = 0; i < n; i++) {
        rm_edl_detail_t d;
        memset(&d, 0, sizeof d);
        for (int j = 0; j < nin; j++) {
            SEXP v = VECTOR_ELT(vals, j);
            in[j].value = x[j] = REAL(v)[XLENGTH(v) == 1 ? 0 : i];
            SEXP e = unc ? VECTOR_ELT(sds, j) : R_NilValue;
            input_sd[j] = in[j].std_dev = (unc && XLENGTH(e) > 0) ? REAL(e)[XLENGTH(e) == 1 ? 0 : i] : 0.0;
        }
        int st;
        if (use_plain) {
            st = plain(s, k, kl, x, res, &d);
            if (st == 0) {
                for (int o = 0; o < nout; o++) {
                    REAL(VECTOR_ELT(value, o))[i] = res[o];
                }
            }
        } else {
            memset(out, 0, (size_t)nout * sizeof(*out));
            st = prop ? f->propagate(s, k, kl, x, input_sd, REAL(correlation), out, gradient, &d)
                      : f->uncertain(s, k, kl, in, out, &d);
            if (st == 0 && prop) {
                for (int o = 0; o < nout; o++) {
                    for (int j = 0; j < nin; j++) {
                        REAL(VECTOR_ELT(gradients, o))[i + n * j] = gradient[o * nin + j];
                    }
                }
            }
            if (st == 0) {
                for (int o = 0; o < nout; o++) {
                    REAL(VECTOR_ELT(value, o))[i] = out[o].value;
                    if (unc) {
                        REAL(VECTOR_ELT(sd, o))[i] = out[o].std_dev;
                        INTEGER(VECTOR_ELT(wk, o))[i] = out[o].warning_kind;
                        SET_STRING_ELT(VECTOR_ELT(wi, o), i,
                                       text_of(out[o].warning_input, out[o].warning_input_len));
                    }
                }
            }
        }
        if (st != 0) {
            SEXP err = edl_error(st, &d, i + 1);
            UNPROTECT(5);
            return err;
        }
    }
    const char *names[] = {"value", "std_dev", "warning_kind", "warning_input", "gradient", ""};
    SEXP result = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(result, 0, value);
    if (unc) {
        SET_VECTOR_ELT(result, 1, sd);
        SET_VECTOR_ELT(result, 2, wk);
        SET_VECTOR_ELT(result, 3, wi);
    }
    SET_VECTOR_ELT(result, 4, gradients);
    UNPROTECT(6);
    return result;
}
