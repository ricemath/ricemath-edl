/* Settings: a block of the C library behind an external pointer, and the config text calls. */
#include <stdlib.h>
#include <string.h>

#include "edl.h"

static void finalize(SEXP ptr)
{
    void *p = R_ExternalPtrAddr(ptr);
    if (p != NULL) {
        free(p);
        R_ClearExternalPtr(ptr);
    }
}

rm_edl_settings *edl_settings_of(SEXP ptr)
{
    if (TYPEOF(ptr) != EXTPTRSXP || R_ExternalPtrAddr(ptr) == NULL) {
        error("not a settings object");
    }
    return (rm_edl_settings *)R_ExternalPtrAddr(ptr);
}

static SEXP wrap(void *block)
{
    SEXP ptr = PROTECT(R_MakeExternalPtr(block, R_NilValue, R_NilValue));
    R_RegisterCFinalizerEx(ptr, finalize, TRUE);
    UNPROTECT(1);
    return ptr;
}

static void *block_new(void)
{
    void *block = NULL;
    size_t align = rm_edl_settings_align();
    if (align < sizeof(void *)) {
        align = sizeof(void *);
    }
    if (posix_memalign(&block, align, rm_edl_settings_size()) != 0) {
        error("out of memory");
    }
    return block;
}

SEXP edl_settings_new(void)
{
    void *block = block_new();
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = rm_edl_settings_default((rm_edl_settings *)block, &d);
    if (st != 0) {
        free(block);
        error("settings default failed");
    }
    return wrap(block);
}

SEXP edl_settings_copy(SEXP ptr)
{
    void *block = block_new();
    memcpy(block, edl_settings_of(ptr), rm_edl_settings_size());
    return wrap(block);
}

static const uint8_t *text_arg(SEXP s, size_t *len)
{
    if (TYPEOF(s) != STRSXP || LENGTH(s) != 1 || STRING_ELT(s, 0) == NA_STRING) {
        error("a single text is needed");
    }
    *len = (size_t)LENGTH(STRING_ELT(s, 0));
    return (const uint8_t *)CHAR(STRING_ELT(s, 0));
}

SEXP edl_settings_get(SEXP ptr, SEXP key)
{
    size_t kl;
    const uint8_t *k = text_arg(key, &kl);
    rm_edl_measured_t m;
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = rm_edl_settings_get(edl_settings_of(ptr), k, kl, &m, &d);
    if (st != 0) {
        return edl_error(st, &d, 0);
    }
    SEXP out = PROTECT(allocVector(REALSXP, 2));
    REAL(out)[0] = m.value;
    REAL(out)[1] = m.std_dev;
    UNPROTECT(1);
    return out;
}

static SEXP status_or_null(int st, const rm_edl_detail_t *d)
{
    return st != 0 ? edl_error(st, d, 0) : R_NilValue;
}

SEXP edl_settings_set(SEXP ptr, SEXP key, SEXP value, SEXP sd)
{
    size_t kl;
    const uint8_t *k = text_arg(key, &kl);
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = rm_edl_settings_set(edl_settings_of(ptr), k, kl, asReal(value), asReal(sd), &d);
    return status_or_null(st, &d);
}

SEXP edl_settings_set_fraction(SEXP ptr, SEXP key, SEXP num, SEXP den)
{
    size_t kl;
    const uint8_t *k = text_arg(key, &kl);
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = rm_edl_settings_set_fraction(edl_settings_of(ptr), k, kl, (int64_t)asReal(num),
                                          (int64_t)asReal(den), &d);
    return status_or_null(st, &d);
}

SEXP edl_settings_set_named(SEXP ptr, SEXP key, SEXP set_key)
{
    size_t kl;
    size_t sl;
    const uint8_t *k = text_arg(key, &kl);
    const uint8_t *s = text_arg(set_key, &sl);
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = rm_edl_settings_set_named(edl_settings_of(ptr), k, kl, s, sl, &d);
    return status_or_null(st, &d);
}

typedef int32_t (*apply_fn)(rm_edl_settings *, const uint8_t *, size_t, size_t *,
                            rm_edl_detail_t *);

static SEXP apply_text(SEXP ptr, SEXP text, apply_fn fn)
{
    size_t tl;
    const uint8_t *t = text_arg(text, &tl);
    size_t applied = 0;
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = fn(edl_settings_of(ptr), t, tl, &applied, &d);
    return st != 0 ? edl_error(st, &d, 0) : ScalarInteger((int)applied);
}

SEXP edl_settings_apply_yaml(SEXP ptr, SEXP text)
{
    return apply_text(ptr, text, rm_edl_settings_apply_yaml);
}

SEXP edl_settings_apply_env_text(SEXP ptr, SEXP text)
{
    return apply_text(ptr, text, rm_edl_settings_apply_env_text);
}

SEXP edl_settings_apply_env_var(SEXP ptr, SEXP name, SEXP value)
{
    size_t nl;
    size_t vl;
    const uint8_t *n = text_arg(name, &nl);
    const uint8_t *v = text_arg(value, &vl);
    int32_t applied = 0;
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = rm_edl_settings_apply_env_var(edl_settings_of(ptr), n, nl, v, vl, &applied, &d);
    return st != 0 ? edl_error(st, &d, 0) : ScalarInteger(applied);
}

SEXP edl_settings_yaml(SEXP ptr)
{
    size_t needed = 0;
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    const rm_edl_settings *s = edl_settings_of(ptr);
    int st = rm_edl_settings_yaml(s, NULL, 0, &needed, &d);
    if (st != 0) {
        return edl_error(st, &d, 0);
    }
    uint8_t *buf = (uint8_t *)R_alloc(needed + 1, 1);
    st = rm_edl_settings_yaml(s, buf, needed, &needed, &d);
    if (st != 0) {
        return edl_error(st, &d, 0);
    }
    return ScalarString(mkCharLenCE((const char *)buf, (int)needed, CE_UTF8));
}

SEXP edl_settings_fingerprint(SEXP ptr)
{
    uint64_t fp = 0;
    rm_edl_detail_t d;
    memset(&d, 0, sizeof d);
    int st = rm_edl_settings_fingerprint(edl_settings_of(ptr), &fp, &d);
    if (st != 0) {
        return edl_error(st, &d, 0);
    }
    char text[32];
    snprintf(text, sizeof text, "%016llx", (unsigned long long)fp);
    return mkString(text);
}

static SEXP utf8(const uint8_t *p, size_t n)
{
    return mkCharLenCE(p ? (const char *)p : "", p ? (int)n : 0, CE_UTF8);
}

/* A list of columns: key, unit, citation, locator, text (character) and exact (logical). */
SEXP edl_settings_info(void)
{
    size_t count = rm_edl_settings_info_count();
    const char *names[] = {"key", "unit", "citation", "locator", "text", "exact", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    for (int c = 0; c < 5; c++) {
        SET_VECTOR_ELT(out, c, allocVector(STRSXP, (R_xlen_t)count));
    }
    SET_VECTOR_ELT(out, 5, allocVector(LGLSXP, (R_xlen_t)count));
    for (size_t i = 0; i < count; i++) {
        rm_edl_setting_info_t info;
        rm_edl_detail_t d;
        memset(&d, 0, sizeof d);
        if (rm_edl_settings_info(i, &info, &d) != 0) {
            UNPROTECT(1);
            return edl_error(RM_EDL_BAD_ARGUMENT, &d, 0);
        }
        SET_STRING_ELT(VECTOR_ELT(out, 0), (R_xlen_t)i, utf8(info.key, info.key_len));
        SET_STRING_ELT(VECTOR_ELT(out, 1), (R_xlen_t)i, utf8(info.unit, info.unit_len));
        SET_STRING_ELT(VECTOR_ELT(out, 2), (R_xlen_t)i, utf8(info.citation, info.citation_len));
        SET_STRING_ELT(VECTOR_ELT(out, 3), (R_xlen_t)i, utf8(info.locator, info.locator_len));
        SET_STRING_ELT(VECTOR_ELT(out, 4), (R_xlen_t)i, utf8(info.text, info.text_len));
        LOGICAL(VECTOR_ELT(out, 5))[i] = info.exact != 0;
    }
    UNPROTECT(1);
    return out;
}
