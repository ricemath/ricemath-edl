/* Shared code of the add-in. It turns Excel arguments into numbers and texts, calls the C library, and
   turns the status into a result or an error cell. The same code runs in the host test program. */
#include "udf.h"

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#include <windows.h>
#define environ _environ
#else
extern char **environ;
#endif

const rm_plain_entry rm_plain_table[] = {
#define RM_UDF(xl, mod, nm, nd, na, fl, names) {xl, #mod, #nm, nd, na, fl, names, rm_t_##mod##_##nm},
#include "udf_list.h"
#undef RM_UDF
};
const size_t rm_plain_count = sizeof rm_plain_table / sizeof rm_plain_table[0];
const rm_u_entry rm_u_table[] = {
#define RM_UDF_U(xl, mod, nm, ni, fl, names) {xl, #mod, #nm, ni, fl, names, rm_u_##mod##_##nm},
#include "udf_u_list.h"
#undef RM_UDF_U
};
const size_t rm_u_count = sizeof rm_u_table / sizeof rm_u_table[0];

/* ---- results: static storage, one result at a time (the functions are not thread safe) ---- */
#define POOL_CHARS (1 << 19)
#define MAX_CELLS 1024
static XLOPER12 g_result;
static XLOPER12 g_cells[MAX_CELLS];
static XCHAR g_pool[POOL_CHARS];
static size_t g_pool_used;
static char g_default_text[65536];
static rm_excel12v_fn g_excel12v;

void rm_xll_set_excel12v(rm_excel12v_fn fn) { g_excel12v = fn; }

static LPXLOPER12 fail_with(int err)
{
    g_result.xltype = xltypeErr;
    g_result.val.err = err;
    return &g_result;
}

int rm_xll_error_for_status(int32_t status)
{
    switch (status) {
    case RM_EDL_OUT_OF_RANGE:
    case RM_EDL_NOT_FINITE:
    case RM_EDL_BAD_STD_DEV:
    case RM_EDL_BAD_CORRELATION:
        return xlerrNum;
    default:
        return xlerrValue;
    }
}

static LPXLOPER12 fail_status(int32_t status) { return fail_with(rm_xll_error_for_status(status)); }

/* Writes a counted UTF-16 string for the UTF-8 text into the pool; returns null when it does not fit. */
static XCHAR *pool_text(const char *s, size_t len)
{
    size_t start = g_pool_used, n = 0, i = 0;
    if (len > RM_CELL_MAX || start + len + 1 >= POOL_CHARS) {
        return NULL;
    }
    while (i < len) {
        unsigned char c = (unsigned char)s[i];
        uint32_t cp = c;
        size_t extra = c >= 0xF0 ? 3 : c >= 0xE0 ? 2 : c >= 0xC0 ? 1 : 0;
        if (extra) {
            cp = c & (0x3Fu >> extra);
        }
        i++;
        while (extra-- && i < len) {
            cp = (cp << 6) | ((unsigned char)s[i++] & 0x3Fu);
        }
        if (start + 1 + n + 2 >= POOL_CHARS) {
            return NULL;
        }
        if (cp >= 0x10000) {
            cp -= 0x10000;
            g_pool[start + 1 + n++] = (XCHAR)(0xD800 + (cp >> 10));
            g_pool[start + 1 + n++] = (XCHAR)(0xDC00 + (cp & 0x3FF));
        } else {
            g_pool[start + 1 + n++] = (XCHAR)cp;
        }
    }
    if (n > RM_CELL_MAX) {
        return NULL;
    }
    g_pool[start] = (XCHAR)n;
    g_pool_used = start + 1 + n;
    return &g_pool[start];
}

long rm_xll_utf8(const XLOPER12 *x, char *out, size_t cap)
{
    size_t n, o = 0, i;
    if (!x || (x->xltype & 0x0FFF) != xltypeStr || !x->val.str) {
        return -1;
    }
    n = x->val.str[0];
    for (i = 1; i <= n; i++) {
        uint32_t cp = x->val.str[i];
        if (cp >= 0xD800 && cp < 0xDC00 && i < n) {
            cp = 0x10000 + ((cp - 0xD800) << 10) + (x->val.str[++i] - 0xDC00u);
        }
        if (o + 4 >= cap) {
            return -1;
        }
        if (cp < 0x80) {
            out[o++] = (char)cp;
        } else if (cp < 0x800) {
            out[o++] = (char)(0xC0 | (cp >> 6));
            out[o++] = (char)(0x80 | (cp & 0x3F));
        } else if (cp < 0x10000) {
            out[o++] = (char)(0xE0 | (cp >> 12));
            out[o++] = (char)(0x80 | ((cp >> 6) & 0x3F));
            out[o++] = (char)(0x80 | (cp & 0x3F));
        } else {
            out[o++] = (char)(0xF0 | (cp >> 18));
            out[o++] = (char)(0x80 | ((cp >> 12) & 0x3F));
            out[o++] = (char)(0x80 | ((cp >> 6) & 0x3F));
            out[o++] = (char)(0x80 | (cp & 0x3F));
        }
    }
    out[o] = 0;
    return (long)o;
}

static LPXLOPER12 text_result(const char *s, size_t len)
{
    g_pool_used = 0;
    g_result.val.str = pool_text(s, len);
    if (!g_result.val.str) {
        return fail_with(xlerrValue);
    }
    g_result.xltype = xltypeStr;
    return &g_result;
}

/* ---- arguments ---- */
static int is_missing(const XLOPER12 *x)
{
    unsigned t = x ? x->xltype & 0x0FFF : xltypeMissing;
    return t == xltypeMissing || t == xltypeNil;
}

static int get_num(const XLOPER12 *x, double *out)
{
    unsigned t = x ? x->xltype & 0x0FFF : 0;
    if (t == xltypeNum) {
        *out = x->val.num;
    } else if (t == xltypeInt) {
        *out = (double)x->val.w;
    } else {
        return 0;
    }
    return 1;
}

/* A range of n numbers (a row, a column or one number). */
static int get_vec(const XLOPER12 *x, int n, double *out)
{
    int i;
    if (n == 1 && get_num(x, out)) {
        return 1;
    }
    if (!x || (x->xltype & 0x0FFF) != xltypeMulti || x->val.array.rows * x->val.array.columns != n ||
        (x->val.array.rows != 1 && x->val.array.columns != 1)) {
        return 0;
    }
    for (i = 0; i < n; i++) {
        if (!get_num(&x->val.array.lparray[i], &out[i])) {
            return 0;
        }
    }
    return 1;
}

/* ---- settings ---- */
static union {
    double align_d;
    long double align_ld;
    uint64_t align_u;
    unsigned char bytes[RM_SETTINGS_BYTES];
} g_block;

int32_t rm_xll_settings_apply(rm_edl_settings *block, char form, const char *text, size_t len, rm_edl_detail_t *detail)
{
    size_t applied = 0;
    const uint8_t *p = (const uint8_t *)text;
    return form == 'e' ? rm_edl_settings_apply_env_text(block, p, len, &applied, detail)
                       : rm_edl_settings_apply_yaml(block, p, len, &applied, detail);
}

/* The defaults, then the default of the caller (RM_EDL_SETTINGS_SET_DEFAULT), then `extra` when it is not empty. */
static int32_t build_settings(rm_edl_settings **out, const char *extra, size_t extra_len, rm_edl_detail_t *detail)
{
    rm_edl_settings *block = (rm_edl_settings *)g_block.bytes;
    int32_t st;
    if (rm_edl_settings_size() > sizeof g_block.bytes || rm_edl_settings_align() > sizeof(long double)) {
        return RM_EDL_INTERNAL;
    }
    st = rm_edl_settings_default(block, detail);
    if (st == 0 && g_default_text[0]) {
        st = rm_xll_settings_apply(block, 'y', g_default_text, strlen(g_default_text), detail);
    }
    if (st == 0 && extra_len) {
        st = rm_xll_settings_apply(block, 'y', extra, extra_len, detail);
    }
    *out = block;
    return st;
}

rm_edl_settings *rm_xll_settings_block(void *storage)
{
    (void)storage;
    rm_edl_detail_t d;
    rm_edl_settings *s = NULL;
    return build_settings(&s, "", 0, &d) == 0 ? s : NULL;
}

void rm_xll_clear_default(void) { g_default_text[0] = 0; }

/* ---- plain functions ---- */
#define TEXT_CAP 70000
static char g_text[TEXT_CAP];

LPXLOPER12 rm_xll_call_plain(int index, LPXLOPER12 *args, int nargs)
{
    const rm_plain_entry *e = &rm_plain_table[index];
    double v[RM_MAX_ARGS], out = 0.0;
    const uint8_t *key = NULL;
    size_t key_len = 0;
    rm_edl_settings *settings = NULL;
    rm_edl_detail_t detail;
    long tl = 0;
    int32_t st;
    int i, has_extra = e->nargs > e->ndbl;
    if (nargs != e->nargs) {
        return fail_with(xlerrValue);
    }
    for (i = 0; i < e->ndbl; i++) {
        if (!get_num(args[i], &v[i])) {
            return fail_with(xlerrValue);
        }
    }
    if (has_extra && !is_missing(args[e->ndbl])) {
        tl = rm_xll_utf8(args[e->ndbl], g_text, sizeof g_text);
        if (tl < 0) {
            return fail_with(xlerrValue);
        }
    }
    if (e->flags & (RM_REQ_KEY | RM_OPT_KEY)) {
        if (tl > 0) {
            key = (const uint8_t *)g_text;
            key_len = (size_t)tl;
        } else if (e->flags & RM_REQ_KEY) {
            return fail_with(xlerrValue);
        }
    }
    if (e->flags & RM_OPT_SETTINGS) {
        st = build_settings(&settings, g_text, (size_t)tl, &detail);
        if (st != 0) {
            return fail_with(xlerrValue);
        }
    }
    st = e->fn(v, key, key_len, settings, &out, &detail);
    if (st != 0) {
        return fail_status(st);
    }
    if (e->flags & RM_OUT_FLAG) {
        g_result.xltype = xltypeBool;
        g_result.val.xbool = out != 0.0;
    } else {
        g_result.xltype = xltypeNum;
        g_result.val.num = out;
    }
    return &g_result;
}

/* ---- uncertain functions: a row of the value, the standard deviation and the note ---- */
LPXLOPER12 rm_xll_call_u(int index, LPXLOPER12 *args, int nargs)
{
    const rm_u_entry *e = &rm_u_table[index];
    double v[RM_MAX_ARGS], sd[RM_MAX_ARGS], corr[RM_MAX_ARGS * RM_MAX_ARGS], grad[RM_MAX_ARGS], c;
    const double *cp = NULL;
    const uint8_t *key = NULL;
    size_t key_len = 0;
    rm_edl_settings *settings = NULL;
    rm_edl_detail_t detail;
    rm_edl_uncertain_t u;
    long tl = 0;
    int32_t st;
    int n = e->ninputs, i;
    char note[160];
    size_t nl = 0;
    if (nargs != (e->flags ? 4 : 3) || n > RM_MAX_ARGS) {
        return fail_with(xlerrValue);
    }
    if (!get_vec(args[0], n, v) || !get_vec(args[1], n, sd)) {
        return fail_with(xlerrValue);
    }
    if (!is_missing(args[2])) {
        if (n == 1 && get_num(args[2], &c)) {
            corr[0] = c;
        } else if (!args[2] || (args[2]->xltype & 0x0FFF) != xltypeMulti || args[2]->val.array.rows != n ||
                   args[2]->val.array.columns != n) {
            return fail_with(xlerrValue);
        } else {
            for (i = 0; i < n * n; i++) {
                if (!get_num(&args[2]->val.array.lparray[i], &corr[i])) {
                    return fail_with(xlerrValue);
                }
            }
        }
        cp = corr;
    }
    if (nargs == 4 && !is_missing(args[3])) {
        tl = rm_xll_utf8(args[3], g_text, sizeof g_text);
        if (tl < 0) {
            return fail_with(xlerrValue);
        }
    }
    if (e->flags & RM_U_KEY) {
        if (tl <= 0) {
            return fail_with(xlerrValue);
        }
        key = (const uint8_t *)g_text;
        key_len = (size_t)tl;
    } else if (e->flags & RM_U_SETTINGS) {
        if (build_settings(&settings, g_text, (size_t)tl, &detail) != 0) {
            return fail_with(xlerrValue);
        }
    }
    st = e->fn(v, sd, cp, key, key_len, settings, &u, grad, &detail);
    if (st != 0) {
        return fail_status(st);
    }
    if (u.warning_kind != RM_EDL_WARNING_NONE) {
        const char *w = u.warning_kind == RM_EDL_WARNING_NEAR_LIMIT ? "near_limit: " : "outside_calibration: ";
        nl = strlen(w);
        memcpy(note, w, nl);
        if (u.warning_input_len < sizeof note - nl) {
            memcpy(note + nl, u.warning_input, u.warning_input_len);
            nl += u.warning_input_len;
        }
    }
    g_pool_used = 0;
    g_cells[0].xltype = xltypeNum;
    g_cells[0].val.num = u.value;
    g_cells[1].xltype = xltypeNum;
    g_cells[1].val.num = u.std_dev;
    g_cells[2].xltype = xltypeStr;
    g_cells[2].val.str = pool_text(note, nl);
    g_result.xltype = xltypeMulti;
    g_result.val.array.lparray = g_cells;
    g_result.val.array.rows = 1;
    g_result.val.array.columns = 3;
    return &g_result;
}

/* ---- settings functions ---- */
static char g_yaml[131072];

static LPXLOPER12 yaml_of(const rm_edl_settings *s)
{
    size_t needed = 0;
    rm_edl_detail_t d;
    if (rm_edl_settings_yaml(s, (uint8_t *)g_yaml, sizeof g_yaml, &needed, &d) != 0 || needed > sizeof g_yaml) {
        return fail_with(xlerrValue);
    }
    return text_result(g_yaml, needed);
}

LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_DEFAULTS(void)
{
    rm_edl_detail_t d;
    rm_edl_settings *s;
    if (rm_edl_settings_size() > sizeof g_block.bytes) {
        return fail_with(xlerrValue);
    }
    s = (rm_edl_settings *)g_block.bytes;
    return rm_edl_settings_default(s, &d) == 0 ? yaml_of(s) : fail_with(xlerrValue);
}

LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_YAML(LPXLOPER12 settings)
{
    rm_edl_detail_t d;
    rm_edl_settings *s;
    long tl = is_missing(settings) ? 0 : rm_xll_utf8(settings, g_text, sizeof g_text);
    if (tl < 0 || build_settings(&s, g_text, (size_t)tl, &d) != 0) {
        return fail_with(xlerrValue);
    }
    return yaml_of(s);
}

LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_SET_DEFAULT(LPXLOPER12 text)
{
    rm_edl_detail_t d;
    rm_edl_settings *s;
    long tl = is_missing(text) ? 0 : rm_xll_utf8(text, g_text, sizeof g_text);
    char saved[sizeof g_default_text];
    if (tl < 0 || (size_t)tl >= sizeof g_default_text) {
        return fail_with(xlerrValue);
    }
    memcpy(saved, g_default_text, sizeof saved);
    g_default_text[0] = 0;
    if (build_settings(&s, g_text, (size_t)tl, &d) != 0) {
        memcpy(g_default_text, saved, sizeof saved);
        return fail_with(xlerrValue);
    }
    memcpy(g_default_text, g_text, (size_t)tl + 1);
    return yaml_of(s);
}

LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_FROM_FILE(LPXLOPER12 path)
{
    rm_edl_detail_t d;
    rm_edl_settings *s;
    char name[1024];
    FILE *f;
    size_t n;
    if (rm_xll_utf8(path, name, sizeof name) <= 0 || !(f = fopen(name, "rb"))) {
        return fail_with(xlerrValue);
    }
    n = fread(g_text, 1, sizeof g_text - 1, f);
    fclose(f);
    if (n >= sizeof g_text - 1 || build_settings(&s, g_text, n, &d) != 0) {
        return fail_with(xlerrValue);
    }
    return yaml_of(s);
}

LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_FROM_ENV(void)
{
    rm_edl_detail_t d;
    rm_edl_settings *s;
    size_t used = 0, i;
    if (build_settings(&s, "", 0, &d) != 0) {
        return fail_with(xlerrValue);
    }
    for (i = 0; environ && environ[i]; i++) {
        size_t l = strlen(environ[i]);
        if (strncmp(environ[i], "RICEMATH_EDL_", 13) == 0 && used + l + 1 < sizeof g_text) {
            memcpy(g_text + used, environ[i], l);
            g_text[used + l] = '\n';
            used += l + 1;
        }
    }
    if (rm_xll_settings_apply(s, 'e', g_text, used, &d) != 0) {
        return fail_with(xlerrValue);
    }
    return yaml_of(s);
}

static size_t put(char *dst, size_t at, const uint8_t *p, size_t n)
{
    memcpy(dst + at, p, n);
    return at + n;
}

LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_DESCRIBE(LPXLOPER12 key)
{
    rm_edl_setting_info_t info;
    rm_edl_detail_t d;
    size_t count = rm_edl_settings_info_count(), i, at = 0;
    long kl = is_missing(key) ? 0 : rm_xll_utf8(key, g_text, sizeof g_text);
    if (kl < 0) {
        return fail_with(xlerrValue);
    }
    if (kl > 0) {
        for (i = 0; i < count; i++) {
            if (rm_edl_settings_info(i, &info, &d) == 0 && info.key_len == (size_t)kl && memcmp(info.key, g_text, (size_t)kl) == 0) {
                at = put(g_yaml, 0, info.key, info.key_len);
                at = put(g_yaml, at, (const uint8_t *)"; unit: ", 8);
                at = put(g_yaml, at, info.unit, info.unit_len);
                at = put(g_yaml, at, (const uint8_t *)"; source: ", 10);
                at = put(g_yaml, at, info.citation, info.citation_len);
                at = put(g_yaml, at, (const uint8_t *)" ", 1);
                at = put(g_yaml, at, info.locator, info.locator_len);
                at = put(g_yaml, at, (const uint8_t *)"; ", 2);
                at = put(g_yaml, at, info.text, info.text_len);
                return text_result(g_yaml, at);
            }
        }
        return fail_with(xlerrValue);
    }
    /* A table of key, unit, source and text for each setting. */
    if (count == 0 || count * 4 > MAX_CELLS) {
        return fail_with(xlerrValue);
    }
    g_pool_used = 0;
    for (i = 0; i < count; i++) {
        const uint8_t *f[4];
        size_t fl[4];
        int j;
        if (rm_edl_settings_info(i, &info, &d) != 0) {
            return fail_with(xlerrValue);
        }
        f[0] = info.key; fl[0] = info.key_len;
        f[1] = info.unit; fl[1] = info.unit_len;
        f[2] = info.citation; fl[2] = info.citation_len;
        f[3] = info.text; fl[3] = info.text_len;
        for (j = 0; j < 4; j++) {
            g_cells[i * 4 + (size_t)j].val.str = pool_text((const char *)f[j], fl[j]);
            g_cells[i * 4 + (size_t)j].xltype = xltypeStr;
            if (!g_cells[i * 4 + (size_t)j].val.str) {
                return fail_with(xlerrValue);
            }
        }
    }
    g_result.xltype = xltypeMulti;
    g_result.val.array.lparray = g_cells;
    g_result.val.array.rows = (int32_t)count;
    g_result.val.array.columns = 4;
    return &g_result;
}

/* ---- registration ---- */
typedef struct {
    const char *name;
    int nargs;
    const char *arg_names;
} hand_entry;

static const hand_entry g_hand[] = {
    {"RM_EDL_SETTINGS_DEFAULTS", 0, ""},       {"RM_EDL_SETTINGS_FROM_FILE", 1, "path"},
    {"RM_EDL_SETTINGS_FROM_ENV", 0, ""},       {"RM_EDL_SETTINGS_SET_DEFAULT", 1, "settings"},
    {"RM_EDL_SETTINGS_YAML", 1, "settings"},   {"RM_EDL_SETTINGS_DESCRIBE", 1, "key"},
};

static LPXLOPER12 reg_text(const char *s)
{
    LPXLOPER12 x = calloc(1, sizeof *x);
    size_t len = strlen(s), n = 0, i;
    XCHAR *w = calloc(len + 1, sizeof(XCHAR));
    if (!x || !w) {
        return NULL;
    }
    for (i = 0; i < len; i++) {
        w[1 + n++] = (unsigned char)s[i]; /* the registration texts are ASCII */
    }
    w[0] = (XCHAR)n;
    x->xltype = xltypeStr;
    x->val.str = w;
    return x;
}

static void reg_free(LPXLOPER12 x)
{
    if (x) {
        free(x->val.str);
        free(x);
    }
}

/* Builds the registration arguments of one function: the same text goes to Excel and to the host test. */
static int register_one(const char *dll, const char *name, int nargs, const char *arg_names)
{
    char types[RM_MAX_ARGS + 8], help[512];
    LPXLOPER12 a[11] = {0};
    XLOPER12 res;
    int i, ok;
    types[0] = 'Q';
    for (i = 0; i < nargs; i++) {
        types[1 + i] = 'Q';
    }
    types[1 + nargs] = 0;
    snprintf(help, sizeof help, "%s: see the page of the add-in", name);
    a[0] = reg_text(dll);
    a[1] = reg_text(name);
    a[2] = reg_text(types);
    a[3] = reg_text(name);
    a[4] = reg_text(arg_names);
    a[5] = reg_text("1");
    a[6] = reg_text("ricemath EDL");
    a[7] = calloc(1, sizeof(XLOPER12));
    a[8] = calloc(1, sizeof(XLOPER12));
    a[9] = reg_text(help);
    a[10] = NULL;
    ok = 1;
    for (i = 0; i < 10; i++) {
        ok = ok && a[i];
    }
    if (ok) {
        a[7]->xltype = xltypeMissing;
        a[8]->xltype = xltypeMissing;
        ok = g_excel12v && g_excel12v(xlfRegister, &res, 10, a) == xlretSuccess;
    }
    for (i = 0; i < 10; i++) {
        reg_free(a[i]);
    }
    return ok;
}

int rm_xll_register_all(const char *dll)
{
    size_t i;
    int ok = 1;
    for (i = 0; i < rm_plain_count; i++) {
        ok &= register_one(dll, rm_plain_table[i].name, rm_plain_table[i].nargs, rm_plain_table[i].arg_names);
    }
    for (i = 0; i < rm_u_count; i++) {
        ok &= register_one(dll, rm_u_table[i].name, rm_u_table[i].flags ? 4 : 3, rm_u_table[i].arg_names);
    }
    for (i = 0; i < sizeof g_hand / sizeof g_hand[0]; i++) {
        ok &= register_one(dll, g_hand[i].name, g_hand[i].nargs, g_hand[i].arg_names);
    }
    return ok;
}

#ifdef _WIN32
RM_XLL_EXPORT int RM_XLL_CALL xlAutoOpen(void)
{
    XLOPER12 name;
    char path[1024];
    HMODULE m = LoadLibraryA("XLCALL32.DLL");
    long n;
    if (m) {
        g_excel12v = (rm_excel12v_fn)(void *)GetProcAddress(m, "Excel12v");
    }
    if (!g_excel12v || g_excel12v(xlGetName, &name, 0, NULL) != xlretSuccess) {
        return 0;
    }
    n = rm_xll_utf8(&name, path, sizeof path);
    g_excel12v(xlFree, NULL, 1, (LPXLOPER12[]){&name});
    return n > 0 && rm_xll_register_all(path);
}

RM_XLL_EXPORT int RM_XLL_CALL xlAutoClose(void) { return 1; }

/* The results are static: Excel has nothing to free. */
RM_XLL_EXPORT void RM_XLL_CALL xlAutoFree12(LPXLOPER12 x) { (void)x; }
#endif
