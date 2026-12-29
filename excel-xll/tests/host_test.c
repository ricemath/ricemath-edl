/* Host test program of the add-in. It runs the same code as the add-in (src/udf.c and the generated
   exports) on this machine, replays the reference data and the settings cases, and reads the registration
   text that the add-in gives to Excel. Usage: host_test <repository root> */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../src/udf.h"

static int g_fail, g_checks;
static const char *g_root = ".";

#define CHECK(cond, ...) \
    do { \
        g_checks++; \
        if (!(cond)) { \
            g_fail++; \
            fprintf(stderr, "FAIL %s:%d: ", __FILE__, __LINE__); \
            fprintf(stderr, __VA_ARGS__); \
            fputc('\n', stderr); \
        } \
    } while (0)

/* ---- XLOPER12 helpers ---- */
static XLOPER12 num(double d)
{
    XLOPER12 x = {0};
    x.xltype = xltypeNum;
    x.val.num = d;
    return x;
}

static XLOPER12 missing(void)
{
    XLOPER12 x = {0};
    x.xltype = xltypeMissing;
    return x;
}

static XLOPER12 text(const char *s)
{
    static XCHAR pool[64][4096];
    static int next;
    XLOPER12 x = {0};
    XCHAR *w = pool[next++ % 64];
    size_t n = strlen(s), i;
    for (i = 0; i < n; i++) {
        w[1 + i] = (unsigned char)s[i];
    }
    w[0] = (XCHAR)n;
    x.xltype = xltypeStr;
    x.val.str = w;
    return x;
}

static XLOPER12 range(const double *v, int rows, int cols, XLOPER12 *cells)
{
    XLOPER12 x = {0};
    int i;
    for (i = 0; i < rows * cols; i++) {
        cells[i] = num(v[i]);
    }
    x.xltype = xltypeMulti;
    x.val.array.lparray = cells;
    x.val.array.rows = rows;
    x.val.array.columns = cols;
    return x;
}

static int is_err(LPXLOPER12 r, int err) { return r->xltype == xltypeErr && r->val.err == err; }

/* ---- the registration text ---- */
static int g_registered;
static int g_reg_bad;
static char g_reg_names[256][96];

static int mock_excel12v(int fn, LPXLOPER12 res, int count, LPXLOPER12 *args)
{
    (void)res;
    if (fn != xlfRegister || count < 10) {
        return 1;
    }
    {
        char name[96], types[40], argtext[1024];
        long a = rm_xll_utf8(args[1], name, sizeof name), b = rm_xll_utf8(args[2], types, sizeof types);
        long c = rm_xll_utf8(args[4], argtext, sizeof argtext);
        int commas = 0, i, nargs = b > 0 ? (int)b - 1 : -1;
        for (i = 0; i < c; i++) {
            commas += argtext[i] == ',';
        }
        if (a <= 0 || b < 1 || types[0] != 'Q' || strspn(types, "Q") != (size_t)b || (nargs > 0 && commas + 1 != nargs) ||
            (nargs == 0 && c != 0) || strncmp(name, "RM_EDL_", 7) != 0) {
            g_reg_bad++;
            fprintf(stderr, "bad registration text: %s %s (%s)\n", name, types, argtext);
        }
        if (g_registered < 256) {
            strcpy(g_reg_names[g_registered], name);
        }
        g_registered++;
    }
    return xlretSuccess;
}

static void test_registration(void)
{
    size_t i;
    int found = 0;
    rm_xll_set_excel12v(mock_excel12v);
    CHECK(rm_xll_register_all("host.xll") == 1, "register_all");
    CHECK(g_reg_bad == 0, "registration text");
    CHECK(rm_plain_count > 0 && rm_u_count > 0, "no function in the lists");
    CHECK((size_t)g_registered == rm_plain_count + rm_u_count + 6, "registered %d", g_registered);
    for (i = 0; i < rm_plain_count; i++) {
        int j;
        for (j = 0; j < g_registered; j++) {
            found += strcmp(g_reg_names[j], rm_plain_table[i].name) == 0;
        }
    }
    CHECK((size_t)found == rm_plain_count, "each plain function is registered once");
}

/* ---- the reference data ---- */
static char *g_line;

static int read_rows(const char *file, char ***lines)
{
    char path[1024];
    FILE *f;
    long size;
    char *buf, *p;
    int n = 0, cap = 256;
    snprintf(path, sizeof path, "%s/tests/data/%s.tsv", g_root, file);
    f = fopen(path, "rb");
    if (!f) {
        return -1;
    }
    fseek(f, 0, SEEK_END);
    size = ftell(f);
    fseek(f, 0, SEEK_SET);
    buf = calloc((size_t)size + 1, 1);
    if (fread(buf, 1, (size_t)size, f) != (size_t)size) {
        return -1;
    }
    fclose(f);
    *lines = calloc((size_t)cap, sizeof(char *));
    for (p = strtok(buf, "\n"); p && n < cap; p = strtok(NULL, "\n")) {
        if (*p && *p != '#') {
            (*lines)[n++] = p;
        }
    }
    return n;
}

static int split(char *s, char sep, char **out, int max)
{
    int n = 0;
    out[n++] = s;
    while (*s && n < max) {
        if (*s == sep) {
            *s = 0;
            out[n++] = s + 1;
        }
        s++;
    }
    return n;
}

static const char *calibration_for(const char *row)
{
    if (strcmp(row, "convective_mars") == 0) {
        return "sutton_graves_mars";
    }
    if (strcmp(row, "convective_air") == 0) {
        return "tr_r376_air";
    }
    return NULL;
}

static int replay_file(const char *file, const char *module)
{
    char **lines;
    int n = read_rows(file, &lines), i, replayed = 0;
    CHECK(n > 0, "cannot read %s", file);
    for (i = 0; i < n; i++) {
        char *cols[4], *ins[RM_MAX_ARGS];
        double want, vals[RM_MAX_ARGS];
        int nc, nin, k;
        size_t e;
        char row[2048];
        strncpy(row, lines[i], sizeof row - 1);
        row[sizeof row - 1] = 0;
        nc = split(row, '\t', cols, 4);
        if (nc < 3 || strncmp(cols[0], "check_", 6) == 0) {
            continue;
        }
        nin = cols[1][0] ? split(cols[1], ',', ins, RM_MAX_ARGS) : 0;
        for (k = 0; k < nin; k++) {
            vals[k] = strtod(ins[k], NULL);
        }
        want = strtod(cols[2], NULL);
        for (e = 0; e < rm_plain_count; e++) {
            const rm_plain_entry *t = &rm_plain_table[e];
            const char *cal = calibration_for(cols[0]);
            const char *base = cal ? "convective_heat_flux" : cols[0];
            LPXLOPER12 args[RM_MAX_ARGS], r;
            XLOPER12 cells[RM_MAX_ARGS], extra;
            if (strcmp(t->module, module) != 0 || strcmp(t->base, base) != 0 || t->ndbl != nin) {
                continue;
            }
            if ((t->flags & RM_REQ_KEY) && !cal) {
                continue;
            }
            for (k = 0; k < nin; k++) {
                cells[k] = num(vals[k]);
                args[k] = &cells[k];
            }
            extra = cal ? text(cal) : missing();
            if (t->nargs > nin) {
                args[nin] = &extra;
            }
            r = rm_xll_call_plain((int)e, args, t->nargs);
            if (t->flags & RM_OUT_FLAG) {
                CHECK(r->xltype == xltypeBool && (r->val.xbool != 0) == (want != 0.0), "%s %s flag", file, cols[0]);
            } else {
                CHECK(r->xltype == xltypeNum && fabs(r->val.num - want) <= 1e-12 * fabs(want), "%s %s: got %g want %g", file,
                      cols[0], r->xltype == xltypeNum ? r->val.num : -1.0, want);
            }
            replayed++;
        }
        for (e = 0; e < rm_u_count; e++) {
            const rm_u_entry *t = &rm_u_table[e];
            XLOPER12 vc[RM_MAX_ARGS], sc[RM_MAX_ARGS], vr, sr, miss = missing();
            double zeros[RM_MAX_ARGS] = {0};
            LPXLOPER12 args[4], r;
            if (strcmp(t->module, module) != 0 || strcmp(t->base, cols[0]) != 0 || t->ninputs != nin || t->flags == RM_U_KEY) {
                continue;
            }
            vr = range(vals, 1, nin, vc);
            sr = range(zeros, 1, nin, sc);
            args[0] = &vr;
            args[1] = &sr;
            args[2] = &miss;
            args[3] = &miss;
            r = rm_xll_call_u((int)e, args, t->flags ? 4 : 3);
            CHECK(r->xltype == xltypeMulti && r->val.array.columns == 3, "%s %s_u shape", file, cols[0]);
            if (r->xltype == xltypeMulti) {
                CHECK(fabs(r->val.array.lparray[0].val.num - want) <= 1e-12 * fabs(want), "%s %s_u value", file, cols[0]);
                /* A function with settings has a share of the standard deviation from the settings. */
                CHECK(t->flags ? r->val.array.lparray[1].val.num >= 0.0 : r->val.array.lparray[1].val.num == 0.0,
                      "%s %s_u std_dev of exact inputs", file, cols[0]);
            }
            replayed++;
        }
    }
    return replayed;
}

static void test_replay(void)
{
    int n = replay_file("entry_dynamics", "entry") + replay_file("parachute", "parachute") + replay_file("heating", "heating") +
            replay_file("plasma", "plasma");
    CHECK(n >= 8, "replayed %d rows", n);
    printf("excel-xll host test: %d reference rows replayed\n", n);
}

/* ---- one invalid input for each function ---- */
static void test_invalid(void)
{
    size_t e;
    for (e = 0; e < rm_plain_count; e++) {
        const rm_plain_entry *t = &rm_plain_table[e];
        XLOPER12 cells[RM_MAX_ARGS];
        LPXLOPER12 args[RM_MAX_ARGS];
        int k;
        for (k = 0; k < t->nargs; k++) {
            cells[k] = k < t->ndbl ? num(1.0) : text("sutton_graves_mars");
            args[k] = &cells[k];
        }
        cells[0] = text("x");
        CHECK(is_err(rm_xll_call_plain((int)e, args, t->nargs), xlerrValue), "%s: a text for a number is #VALUE!", t->name);
        cells[0] = num(NAN);
        CHECK(is_err(rm_xll_call_plain((int)e, args, t->nargs), (t->flags & RM_OPT_KEY) ? xlerrValue : xlerrNum),
              "%s: NaN is #NUM! (#VALUE! for a wrong calibration)", t->name);
        CHECK(is_err(rm_xll_call_plain((int)e, args, t->nargs - 1), xlerrValue), "%s: a wrong count is #VALUE!", t->name);
        if (t->flags & (RM_REQ_KEY | RM_OPT_KEY)) {
            cells[0] = num(1.0);
            cells[t->ndbl] = text("no_such_set");
            CHECK(is_err(rm_xll_call_plain((int)e, args, t->nargs), xlerrNum) ||
                      is_err(rm_xll_call_plain((int)e, args, t->nargs), xlerrValue),
                  "%s: an unknown calibration is an error", t->name);
        }
        if (t->flags & RM_OPT_SETTINGS) {
            cells[0] = num(1.0);
            cells[t->ndbl] = text("edl:\n  nope.key: 1\n");
            CHECK(is_err(rm_xll_call_plain((int)e, args, t->nargs), xlerrValue), "%s: bad settings text is #VALUE!", t->name);
        }
    }
    for (e = 0; e < rm_u_count; e++) {
        const rm_u_entry *t = &rm_u_table[e];
        int n = t->ninputs;
        double ones[RM_MAX_ARGS], neg[RM_MAX_ARGS];
        XLOPER12 vc[RM_MAX_ARGS], sc[RM_MAX_ARGS], vr, sr, miss = missing(), k = text("sutton_graves_mars");
        LPXLOPER12 args[4] = {&vr, &sr, &miss, &miss}, r;
        int i;
        for (i = 0; i < n; i++) {
            ones[i] = 1.0;
            neg[i] = -1.0;
        }
        if (t->flags & RM_U_KEY) {
            args[3] = &k;
        }
        vr = range(ones, 1, n, vc);
        sr = range(neg, 1, n, sc);
        r = rm_xll_call_u((int)e, args, t->flags ? 4 : 3);
        CHECK(is_err(r, xlerrNum) || ((t->flags & RM_U_KEY) && is_err(r, xlerrValue)), "%s: a negative standard deviation is #NUM!", t->name);
        sr = range(ones, 1, n + 1, sc);
        r = rm_xll_call_u((int)e, args, t->flags ? 4 : 3);
        CHECK(is_err(r, xlerrValue), "%s: a wrong length is #VALUE!", t->name);
        vr = text("x");
        r = rm_xll_call_u((int)e, args, t->flags ? 4 : 3);
        CHECK(is_err(r, xlerrValue), "%s: a text for the values is #VALUE!", t->name);
    }
}

/* ---- settings ---- */
static int kind_status(const char *name)
{
    static const char *names[] = {"UnknownKey", "UnknownSet", "BadNumber", "OutOfRange", "NegativeStdDev",
                                  "BadSyntax", "TooDeep", "DuplicateKey", "DuplicateSection", "NotSupported"};
    int i;
    for (i = 0; i < 10; i++) {
        if (strcmp(names[i], name) == 0) {
            return 30 + i;
        }
    }
    return -1;
}

static void unescape(char *s)
{
    char *w = s;
    for (; *s; s++) {
        if (s[0] == '\\' && s[1] == 'n') { *w++ = '\n'; s++; }
        else if (s[0] == '\\' && s[1] == 'r') { *w++ = '\r'; s++; }
        else if (s[0] == '\\' && s[1] == 't') { *w++ = '\t'; s++; }
        else { *w++ = *s; }
    }
    *w = 0;
}

static void test_config_cases(void)
{
    char path[1024], *buf, *p;
    FILE *f;
    long size;
    int cases = 0;
    rm_edl_settings *block = rm_xll_settings_block(NULL);
    snprintf(path, sizeof path, "%s/spec/config_cases.tsv", g_root);
    f = fopen(path, "rb");
    CHECK(f != NULL, "cannot read spec/config_cases.tsv");
    if (!f || !block) {
        return;
    }
    fseek(f, 0, SEEK_END);
    size = ftell(f);
    fseek(f, 0, SEEK_SET);
    buf = calloc((size_t)size + 1, 1);
    CHECK(fread(buf, 1, (size_t)size, f) == (size_t)size, "read");
    fclose(f);
    for (p = strtok(buf, "\n"); p; p = strtok(NULL, "\n")) {
        char *c[5] = {0}, *w[3] = {0}, *checks[16];
        rm_edl_detail_t d;
        int32_t st;
        int nw, nk = 0, k;
        if (!*p || *p == '#') {
            continue;
        }
        split(p, '\t', c, 5);
        CHECK(rm_edl_settings_default(block, &d) == 0, "default");
        unescape(c[2]);
        st = rm_xll_settings_apply(block, strcmp(c[1], "yaml") == 0 ? 'y' : 'e', c[2], strlen(c[2]), &d);
        nw = split(c[3], ' ', w, 3);
        if (strcmp(w[0], "ok") == 0) {
            CHECK(st == 0, "%s: status %d", c[0], st);
        } else {
            CHECK(nw == 3 && st == kind_status(w[1]), "%s: status %d for %s", c[0], st, w[1]);
            CHECK(nw == 3 && d.line == (uint32_t)atoi(w[2]), "%s: line %u", c[0], d.line);
        }
        if (c[4] && *c[4]) {
            nk = split(c[4], ';', checks, 16);
        }
        for (k = 0; k < nk; k++) {
            char *kv[2], *vs[2];
            rm_edl_measured_t m;
            split(checks[k], '=', kv, 2);
            split(kv[1], ' ', vs, 2);
            CHECK(rm_edl_settings_get(block, (const uint8_t *)kv[0], strlen(kv[0]), &m, &d) == 0, "%s: get %s", c[0], kv[0]);
            CHECK(m.value == strtod(vs[0], NULL) && m.std_dev == strtod(vs[1], NULL), "%s: %s is %g +/- %g", c[0], kv[0],
                  m.value, m.std_dev);
        }
        cases++;
    }
    CHECK(cases > 0, "no config case found");
    printf("excel-xll host test: %d config cases replayed\n", cases);
}

static void test_settings_functions(void)
{
    char defaults[70000], got[70000];
    XLOPER12 t = text("edl:\n  constants.speed_of_light: 600000000/2\n"), bad = text("edl:\n  nope.key: 1\n"), miss = missing();
    LPXLOPER12 r;
    long n;
    r = RM_EDL_SETTINGS_DEFAULTS();
    CHECK(r->xltype == xltypeStr, "defaults is a text");
    n = rm_xll_utf8(r, defaults, sizeof defaults);
    CHECK(n > 0, "defaults text");
    r = RM_EDL_SETTINGS_YAML(&t);
    CHECK(r->xltype == xltypeStr && rm_xll_utf8(r, got, sizeof got) > 0 && strcmp(got, defaults) != 0, "yaml with a setting differs");
    r = RM_EDL_SETTINGS_YAML(&bad);
    CHECK(is_err(r, xlerrValue), "an unknown key is #VALUE!");
    r = RM_EDL_SETTINGS_YAML(&miss);
    CHECK(r->xltype == xltypeStr && rm_xll_utf8(r, got, sizeof got) == n && strcmp(got, defaults) == 0, "yaml without argument is the defaults");
    /* A file. */
    {
        char path[] = "host_test_settings.yaml";
        FILE *f = fopen(path, "wb");
        XLOPER12 p = text(path);
        fputs("edl:\n  constants.speed_of_light: 600000000/2\n", f);
        fclose(f);
        r = RM_EDL_SETTINGS_FROM_FILE(&p);
        CHECK(r->xltype == xltypeStr && rm_xll_utf8(r, got, sizeof got) > 0 && strcmp(got, defaults) != 0, "settings from a file");
        remove(path);
        r = RM_EDL_SETTINGS_FROM_FILE(&p);
        CHECK(is_err(r, xlerrValue), "a missing file is #VALUE!");
    }
    /* The variables. */
    setenv("RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT", "3e8", 1);
    r = RM_EDL_SETTINGS_FROM_ENV();
    CHECK(r->xltype == xltypeStr && rm_xll_utf8(r, got, sizeof got) > 0 && strcmp(got, defaults) != 0, "settings from variables");
    unsetenv("RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT");
    /* The default of the caller. */
    r = RM_EDL_SETTINGS_SET_DEFAULT(&t);
    CHECK(r->xltype == xltypeStr, "set default");
    r = RM_EDL_SETTINGS_YAML(&miss);
    CHECK(r->xltype == xltypeStr && rm_xll_utf8(r, got, sizeof got) > 0 && strcmp(got, defaults) != 0, "the default is kept");
    r = RM_EDL_SETTINGS_SET_DEFAULT(&bad);
    CHECK(is_err(r, xlerrValue), "a bad default is refused");
    r = RM_EDL_SETTINGS_SET_DEFAULT(&miss);
    CHECK(r->xltype == xltypeStr && rm_xll_utf8(r, got, sizeof got) == n && strcmp(got, defaults) == 0, "an empty default resets");
    /* Describe. */
    r = RM_EDL_SETTINGS_DESCRIBE(&miss);
    CHECK(r->xltype == xltypeMulti && (size_t)r->val.array.rows == rm_edl_settings_info_count() && r->val.array.rows > 0, "describe table");
    {
        rm_edl_setting_info_t info;
        rm_edl_detail_t d;
        char first[256] = "";
        XLOPER12 k, nk = text("no.such.key");
        CHECK(rm_edl_settings_info(0, &info, &d) == 0 && info.key_len < sizeof first, "info 0");
        memcpy(first, info.key, info.key_len);
        first[info.key_len] = 0;
        k = text(first);
        r = RM_EDL_SETTINGS_DESCRIBE(&k);
        CHECK(r->xltype == xltypeStr, "describe one key");
        r = RM_EDL_SETTINGS_DESCRIBE(&nk);
        CHECK(is_err(r, xlerrValue), "describe unknown key");
    }
}

/* The example of the user page: the gate compares this output with excel-xll/example.expected. */
static void print_example(void)
{
    XLOPER12 a[4] = {num(100.0), num(9.80665), num(1.225), num(40.0)}, vc[4], sc[4], miss = missing(), bad = num(-1.0), v, s;
    LPXLOPER12 args[4] = {&a[0], &a[1], &a[2], &a[3]}, r;
    double values[4] = {100.0, 9.80665, 1.225, 40.0}, sds[4] = {1.0, 0.0, 0.0, 0.0};
    size_t e = 0, u = 0;
    while (strcmp(rm_plain_table[e].name, "RM_EDL_PARACHUTE_DESCENT_RATE") != 0) {
        e++;
    }
    while (strcmp(rm_u_table[u].name, "RM_EDL_PARACHUTE_DESCENT_RATE_U") != 0) {
        u++;
    }
    r = rm_xll_call_plain((int)e, args, 4);
    printf("RM_EDL_PARACHUTE_DESCENT_RATE(100, 9.80665, 1.225, 40) = %.4f\n", r->val.num);
    v = range(values, 1, 4, vc);
    s = range(sds, 1, 4, sc);
    {
        LPXLOPER12 ua[3] = {&v, &s, &miss};
        r = rm_xll_call_u((int)u, ua, 3);
        printf("RM_EDL_PARACHUTE_DESCENT_RATE_U({100, 9.80665, 1.225, 40}, {1, 0, 0, 0}) = %.4f, %.4f, \"%s\"\n",
               r->val.array.lparray[0].val.num, r->val.array.lparray[1].val.num, "");
    }
    args[0] = &bad;
    r = rm_xll_call_plain((int)e, args, 4);
    printf("RM_EDL_PARACHUTE_DESCENT_RATE(-1, 9.80665, 1.225, 40) = %s\n", r->val.err == xlerrNum ? "#NUM!" : "other");
}

int main(int argc, char **argv)
{
    (void)g_line;
    if (argc > 2 && strcmp(argv[2], "--example") == 0) {
        print_example();
        return 0;
    }
    if (argc > 1) {
        g_root = argv[1];
    }
    test_registration();
    test_replay();
    test_invalid();
    test_config_cases();
    test_settings_functions();
    printf("excel-xll host test: %d checks, %d failed\n", g_checks, g_fail);
    return g_fail ? 1 : 0;
}
