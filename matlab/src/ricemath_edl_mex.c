/* MEX gateway of the MATLAB package ricemath.edl. It calls the C library and holds no formula.
   Calls: [v, s, w, vim, sim] = ricemath_edl_mex(name, uncertain, values, std_devs, corr, key, settings)
   and the settings calls named "settings_*" and "env". Settings are a uint8 vector (the opaque block). */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ctx.h"

extern char **environ;

static unsigned char *g_default; /* the default settings of the program (aligned inside g_raw) */
static void *g_raw;
static size_t g_size, g_align;

static const char *kind_name(int s) {
    switch (s) {
    case 1: return "NullPointer";   case 2: return "Internal";        case 3: return "BadArgument";
    case 4: return "LengthMismatch"; case 10: return "OutOfRange";    case 11: return "NotFinite";
    case 12: return "BadSetting";   case 20: return "BadStdDev";      case 21: return "BadCorrelation";
    case 22: return "Unavailable";  case 30: return "UnknownKey";     case 31: return "UnknownSet";
    case 32: return "BadNumber";    case 33: return "OutOfRange";     case 34: return "NegativeStdDev";
    case 35: return "BadSyntax";    case 36: return "TooDeep";        case 37: return "DuplicateKey";
    case 38: return "DuplicateSection"; case 39: return "NotSupported";
    default: return "Internal";
    }
}

static void raise_text(const char *kind, const char *argument, const char *reason, unsigned line, long element) {
    char id[96], msg[700], where[80] = "", arg[200] = "";
    snprintf(id, sizeof id, "ricemath:edl:%s", kind);
    if (line) snprintf(where, sizeof where, "line %u: ", line);
    if (element > 0) snprintf(where + strlen(where), sizeof where - strlen(where), "element %ld: ", element);
    if (argument && *argument) snprintf(arg, sizeof arg, " (argument %s)", argument);
    snprintf(msg, sizeof msg, "%s%s: %s%s", where, kind, reason, arg);
    mexErrMsgIdAndTxt(id, "%s", msg);
}

static void raise(int status, const rm_edl_detail_t *d, long element) {
    char arg[160], reason[300];
    size_t a = d->argument_len < sizeof arg - 1 ? d->argument_len : sizeof arg - 1;
    size_t r = d->reason_len < sizeof reason - 1 ? d->reason_len : sizeof reason - 1;
    if (d->argument) memcpy(arg, d->argument, a); else a = 0;
    if (d->reason) memcpy(reason, d->reason, r); else r = 0;
    arg[a] = 0;
    reason[r] = 0;
    raise_text(kind_name(status), arg, reason, d->line, element);
}

static void init(void) {
    rm_edl_detail_t d;
    if (g_default) return;
    g_size = rm_edl_settings_size();
    g_align = rm_edl_settings_align();
    g_raw = malloc(g_size + g_align);
    if (!g_raw) mexErrMsgIdAndTxt("ricemath:edl:Internal", "out of memory");
    g_default = (unsigned char *)(((uintptr_t)g_raw + g_align - 1) / g_align * g_align);
    memset(&d, 0, sizeof d);
    if (rm_edl_settings_default((rm_edl_settings *)g_default, &d)) raise(2, &d, 0);
    mexLock();
}

/* A copy of the settings blob in aligned memory; an empty argument gives the default settings. */
static rm_edl_settings *copy_settings(const mxArray *a) {
    unsigned char *raw, *p;
    init();
    raw = (unsigned char *)mxMalloc(g_size + g_align);
    p = (unsigned char *)(((uintptr_t)raw + g_align - 1) / g_align * g_align);
    if (!a || mxIsEmpty(a)) {
        memcpy(p, g_default, g_size);
    } else {
        if (!mxIsUint8(a) || mxGetNumberOfElements(a) != g_size)
            raise_text("BadArgument", "settings", "not a settings value of this library", 0, 0);
        memcpy(p, mxGetData(a), g_size);
    }
    return (rm_edl_settings *)p;
}

static mxArray *blob(const rm_edl_settings *s) {
    mxArray *r = mxCreateNumericMatrix(g_size, 1, mxUINT8_CLASS, mxREAL);
    memcpy(mxGetData(r), s, g_size);
    return r;
}

static char *text_of(const mxArray *a, const char *what) {
    if (!a || !mxIsChar(a)) raise_text("BadArgument", what, "a text is needed", 0, 0);
    return mxArrayToString(a);
}

static mxArray *mx_text(const uint8_t *p, size_t n) {
    char *s = (char *)mxMalloc(n + 1);
    mxArray *r;
    if (n) memcpy(s, p, n);
    s[n] = 0;
    r = mxCreateString(s);
    mxFree(s);
    return r;
}

static const double *numbers(const mxArray *a, size_t n, const char *what) {
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a) || mxGetNumberOfElements(a) != n)
        raise_text("BadArgument", what, "a real full double array of the required size is needed", 0, 0);
    return mxGetPr(a);
}

static double scalar(const mxArray *a, const char *what) {
    return *numbers(a, 1, what);
}

static int64_t integer(const mxArray *a, const char *what) {
    if (!mxIsInt64(a) || mxGetNumberOfElements(a) != 1)
        raise_text("BadArgument", what, "an int64 scalar is needed", 0, 0);
    return *(const int64_t *)mxGetData(a);
}

static void settings_call(const char *name, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    rm_edl_detail_t d;
    rm_edl_settings *s;
    int st;
    memset(&d, 0, sizeof d);
    if (!strcmp(name, "settings_default")) {
        s = copy_settings(0);
        if (rm_edl_settings_default(s, &d)) raise(2, &d, 0); /* the library default, not the program default */
        plhs[0] = blob(s);
        return;
    }
    if (nrhs < 2) raise_text("BadArgument", "settings", "an argument is missing", 0, 0);
    s = copy_settings(prhs[1]);
    if (!strcmp(name, "settings_set_default")) {
        memcpy(g_default, s, g_size);
    } else if (!strcmp(name, "settings_apply_yaml") || !strcmp(name, "settings_apply_env_text")) {
        size_t applied = 0, len;
        char *t;
        if (nrhs < 3) raise_text("BadArgument", "text", "an argument is missing", 0, 0);
        t = text_of(prhs[2], "text");
        len = strlen(t);
        st = !strcmp(name, "settings_apply_yaml")
                 ? rm_edl_settings_apply_yaml(s, (const uint8_t *)t, len, &applied, &d)
                 : rm_edl_settings_apply_env_text(s, (const uint8_t *)t, len, &applied, &d);
        if (st) raise(st, &d, 0);
        plhs[0] = blob(s);
        plhs[1] = mxCreateDoubleScalar((double)applied);
        return;
    } else if (!strcmp(name, "settings_set")) {
        char *k;
        double sd = nrhs > 4 ? mxGetScalar(prhs[4]) : 0.0;
        if (nrhs < 4) raise_text("BadArgument", "value", "an argument is missing", 0, 0);
        k = text_of(prhs[2], "key");
        st = rm_edl_settings_set(s, (const uint8_t *)k, strlen(k), mxGetScalar(prhs[3]), sd, &d);
        if (st) raise(st, &d, 0);
    } else if (!strcmp(name, "settings_set_fraction")) {
        char *k;
        if (nrhs != 5) raise_text("BadArgument", "fraction", "key, numerator and denominator are needed", 0, 0);
        k = text_of(prhs[2], "key");
        st = rm_edl_settings_set_fraction(s, (const uint8_t *)k, strlen(k),
                                         integer(prhs[3], "numerator"), integer(prhs[4], "denominator"), &d);
        if (st) raise(st, &d, 0);
    } else if (!strcmp(name, "settings_set_named")) {
        char *k, *set;
        if (nrhs != 4) raise_text("BadArgument", "set", "key and set key are needed", 0, 0);
        k = text_of(prhs[2], "key");
        set = text_of(prhs[3], "set_key");
        st = rm_edl_settings_set_named(s, (const uint8_t *)k, strlen(k), (const uint8_t *)set, strlen(set), &d);
        if (st) raise(st, &d, 0);
    } else if (!strcmp(name, "settings_validate")) {
        st = rm_edl_settings_validate(s, &d);
        if (st) raise(st, &d, 0);
        plhs[0] = mxCreateLogicalScalar(1);
        return;
    } else if (!strcmp(name, "settings_fingerprint")) {
        uint64_t value;
        st = rm_edl_settings_fingerprint(s, &value, &d);
        if (st) raise(st, &d, 0);
        plhs[0] = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        memcpy(mxGetData(plhs[0]), &value, sizeof value);
        return;
    } else if (!strcmp(name, "settings_get")) {
        rm_edl_measured_t m;
        char *k;
        if (nrhs < 3) raise_text("BadArgument", "key", "an argument is missing", 0, 0);
        k = text_of(prhs[2], "key");
        st = rm_edl_settings_get(s, (const uint8_t *)k, strlen(k), &m, &d);
        if (st) raise(st, &d, 0);
        plhs[0] = mxCreateDoubleScalar(m.value);
        plhs[1] = mxCreateDoubleScalar(m.std_dev);
        return;
    } else if (!strcmp(name, "settings_yaml")) {
        size_t needed = 0, cap = 4096;
        uint8_t *buf = (uint8_t *)mxMalloc(cap);
        st = rm_edl_settings_yaml(s, buf, cap, &needed, &d);
        if (st == 0 && needed > cap) {
            buf = (uint8_t *)mxRealloc(buf, needed);
            st = rm_edl_settings_yaml(s, buf, needed, &needed, &d);
        }
        if (st) raise(st, &d, 0);
        plhs[0] = mx_text(buf, needed);
        return;
    } else if (!strcmp(name, "settings_describe")) {
        size_t n = rm_edl_settings_info_count(), i;
        mxArray *keys = mxCreateCellMatrix(n, 1), *units = mxCreateCellMatrix(n, 1);
        mxArray *cites = mxCreateCellMatrix(n, 1), *vals = mxCreateDoubleMatrix(n, 1, mxREAL);
        mxArray *sds = mxCreateDoubleMatrix(n, 1, mxREAL);
        for (i = 0; i < n; i++) {
            rm_edl_setting_info_t info;
            rm_edl_measured_t m;
            if (rm_edl_settings_info(i, &info, &d)) raise(3, &d, 0);
            mxSetCell(keys, i, mx_text(info.key, info.key_len));
            mxSetCell(units, i, mx_text(info.unit, info.unit_len));
            mxSetCell(cites, i, mx_text(info.citation, info.citation_len));
            if (rm_edl_settings_get(s, info.key, info.key_len, &m, &d)) { /* a set of numbers */
                m.value = mxGetNaN();
                m.std_dev = mxGetNaN();
            }
            mxGetPr(vals)[i] = m.value;
            mxGetPr(sds)[i] = m.std_dev;
        }
        plhs[0] = keys; plhs[1] = units; plhs[2] = cites; plhs[3] = vals; plhs[4] = sds;
        return;
    } else {
        raise_text("BadArgument", "name", "unknown call", 0, 0);
    }
    plhs[0] = blob(s);
}

static void env_call(mxArray *plhs[]) {
    size_t cap = 1, n = 0;
    char **e;
    char *buf;
    for (e = environ; e && *e; e++) cap += strlen(*e) + 1;
    buf = (char *)mxMalloc(cap);
    for (e = environ; e && *e; e++)
        if (!strncmp(*e, "RICEMATH_EDL_", 13)) n += (size_t)sprintf(buf + n, "%s\n", *e);
    buf[n] = 0;
    plhs[0] = mxCreateString(buf);
}

/* Record calls preserve the C field names; all mathematical work stays in the core. */
static int record_call(const char *name, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    rm_edl_detail_t d = {0};
    int st;
    if (!strcmp(name, "is_blacked_out")) {
        int32_t flag;
        if (nrhs != 3 && nrhs != 5)
            raise_text("BadArgument", "inputs", "density, frequency and optional Settings pair are needed", 0, 0);
        if (nrhs == 5) {
            if (strcmp(text_of(prhs[3], "option"), "Settings"))
                raise_text("BadArgument", "option", "the option must be Settings", 0, 0);
            st = rm_edl_plasma_is_blacked_out_with(copy_settings(prhs[4]), scalar(prhs[1], "density"),
                                                  scalar(prhs[2], "frequency"), &flag, &d);
        } else {
            st = rm_edl_plasma_is_blacked_out_with(copy_settings(0), scalar(prhs[1], "density"),
                                                  scalar(prhs[2], "frequency"), &flag, &d);
        }
        if (st) raise(st, &d, 0);
        plhs[0] = mxCreateLogicalScalar(flag);
    } else if (!strcmp(name, "mixture_coefficient")) {
        size_t n, i;
        const uint8_t **keys;
        size_t *lens;
        const double *fractions;
        rm_edl_measured_t result;
        if (nrhs != 3 || !mxIsCell(prhs[1]))
            raise_text("BadArgument", "keys", "a cell array of keys and mass fractions are needed", 0, 0);
        n = mxGetNumberOfElements(prhs[1]);
        fractions = numbers(prhs[2], n, "mass_fractions");
        keys = mxCalloc(n, sizeof *keys);
        lens = mxCalloc(n, sizeof *lens);
        for (i = 0; i < n; ++i) {
            keys[i] = (const uint8_t *)text_of(mxGetCell(prhs[1], i), "key");
            lens[i] = strlen((const char *)keys[i]);
        }
        st = rm_edl_heating_mixture_coefficient(keys, lens, fractions, n, &result, &d);
        if (st) raise(st, &d, 0);
        plhs[0] = mxCreateDoubleScalar(result.value);
        plhs[1] = mxCreateDoubleScalar(result.std_dev);
    } else if (!strcmp(name, "within_deployment_limits")) {
        const char *fields[] = {"mach_min", "mach_max", "dynamic_pressure_min_pa", "dynamic_pressure_max_pa"};
        const char *out_fields[] = {"mach_min", "mach_max", "dynamic_pressure_min", "dynamic_pressure_max", "all"};
        double limits[4];
        rm_edl_deployment_limits_t input;
        rm_edl_limit_check_t result;
        int i;
        if (nrhs != 4 || !mxIsStruct(prhs[3]) || mxGetNumberOfElements(prhs[3]) != 1)
            raise_text("BadArgument", "limits", "a limits struct is needed", 0, 0);
        for (i = 0; i < 4; ++i) {
            const mxArray *field = mxGetField(prhs[3], 0, fields[i]);
            if (!field) raise_text("BadArgument", fields[i], "a limits field is missing", 0, 0);
            limits[i] = scalar(field, fields[i]);
        }
        input.mach_min = limits[0]; input.mach_max = limits[1];
        input.dynamic_pressure_min_pa = limits[2]; input.dynamic_pressure_max_pa = limits[3];
        st = rm_edl_parachute_within_deployment_limits(scalar(prhs[1], "mach"), scalar(prhs[2], "pressure"), &input, &result, &d);
        if (st) raise(st, &d, 0);
        plhs[0] = mxCreateStructMatrix(1, 1, 5, out_fields);
        mxSetField(plhs[0], 0, out_fields[0], mxCreateLogicalScalar(result.mach_min));
        mxSetField(plhs[0], 0, out_fields[1], mxCreateLogicalScalar(result.mach_max));
        mxSetField(plhs[0], 0, out_fields[2], mxCreateLogicalScalar(result.dynamic_pressure_min));
        mxSetField(plhs[0], 0, out_fields[3], mxCreateLogicalScalar(result.dynamic_pressure_max));
        mxSetField(plhs[0], 0, out_fields[4], mxCreateLogicalScalar(result.all));
    } else if (!strcmp(name, "wind_drift")) {
        const char *fields[] = {"east_m", "north_m", "time_s"};
        rm_edl_wind_drift_t result;
        size_t n;
        if (nrhs != 5) raise_text("BadArgument", "layers", "four layer arrays are needed", 0, 0);
        n = mxGetNumberOfElements(prhs[1]);
        st = rm_edl_parachute_wind_drift(numbers(prhs[1], n, "heights"), numbers(prhs[2], n, "rates"),
                                       numbers(prhs[3], n, "east"), numbers(prhs[4], n, "north"), n, &result, &d);
        if (st) raise(st, &d, 0);
        plhs[0] = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(plhs[0], 0, fields[0], mxCreateDoubleScalar(result.east_m));
        mxSetField(plhs[0], 0, fields[1], mxCreateDoubleScalar(result.north_m));
        mxSetField(plhs[0], 0, fields[2], mxCreateDoubleScalar(result.time_s));
    } else if (!strcmp(name, "landing_ellipse")) {
        const char *fields[] = {"major_m", "minor_m", "angle_rad", "share_inside"};
        rm_edl_landing_ellipse_t result;
        const double *v;
        double covariance[4];
        if (nrhs != 3 || mxGetM(prhs[1]) != 2 || mxGetN(prhs[1]) != 2)
            raise_text("BadArgument", "covariance", "a 2 by 2 matrix and k are needed", 0, 0);
        v = numbers(prhs[1], 4, "covariance");
        covariance[0] = v[0]; covariance[1] = v[2]; covariance[2] = v[1]; covariance[3] = v[3];
        st = rm_edl_parachute_landing_ellipse(covariance, scalar(prhs[2], "k"), &result, &d);
        if (st) raise(st, &d, 0);
        plhs[0] = mxCreateStructMatrix(1, 1, 4, fields);
        mxSetField(plhs[0], 0, fields[0], mxCreateDoubleScalar(result.major_m));
        mxSetField(plhs[0], 0, fields[1], mxCreateDoubleScalar(result.minor_m));
        mxSetField(plhs[0], 0, fields[2], mxCreateDoubleScalar(result.angle_rad));
        mxSetField(plhs[0], 0, fields[3], mxCreateDoubleScalar(result.share_inside));
    } else return 0;
    return 1;
}

static const char *warning_text(const rm_edl_uncertain_t *u, char *buf, size_t cap) {
    const char *kind = u->warning_kind == 1 ? "NearLimit" : u->warning_kind == 2 ? "OutsideCalibration" : 0;
    size_t n = u->warning_input_len < 100 ? u->warning_input_len : 100;
    if (!kind) return "";
    snprintf(buf, cap, "%s: %.*s", kind, (int)n, u->warning_input ? (const char *)u->warning_input : "");
    return buf;
}

static void function_call(mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char *name, *key = 0, wbuf[160];
    const rm_fn *f;
    rm_ctx c;
    double corr[256];
    int uncertain, i, j, nin, with_corr = 0;
    size_t n = 1, k;
    mwSize dims[2] = {1, 1};
    const double *val[16], *sd[16];
    size_t nv[16], ns[16];
    double *ov, *os, *ovi = 0, *osi = 0;
    mxArray *warn;
    if (nrhs != 7) raise_text("BadArgument", "call", "wrong number of arguments", 0, 0);
    name = text_of(prhs[0], "name");
    for (f = RM_FNS; f->name && strcmp(f->name, name); f++) {}
    if (!f->name) raise_text("BadArgument", "name", "unknown function", 0, 0);
    nin = f->nin;
    uncertain = (int)mxGetScalar(prhs[1]);
    if (nin > 16 || !mxIsCell(prhs[2]) || (int)mxGetNumberOfElements(prhs[2]) != nin || !mxIsCell(prhs[3]) ||
        (int)mxGetNumberOfElements(prhs[3]) != nin)
        raise_text("BadArgument", "arguments", "wrong number of arguments", 0, 0);
    for (i = 0; i < nin; i++) {
        const mxArray *a = mxGetCell(prhs[2], i), *b = mxGetCell(prhs[3], i);
        if (!mxIsDouble(a) || mxIsComplex(a) || !mxIsDouble(b) || mxIsComplex(b))
            raise_text("BadArgument", "arguments", "a real double array is needed", 0, 0);
        nv[i] = mxGetNumberOfElements(a);
        ns[i] = mxGetNumberOfElements(b);
        val[i] = mxGetPr(a);
        sd[i] = mxGetPr(b);
        if (nv[i] != 1 && n == 1) {
            n = nv[i];
            dims[0] = mxGetM(a);
            dims[1] = mxGetN(a);
        }
    }
    for (i = 0; i < nin; i++)
        if ((nv[i] != 1 && nv[i] != n) || (ns[i] != 1 && ns[i] != n))
            raise_text("BadArgument", "arguments", "the arrays differ in size", 0, 0);
    if (!mxIsEmpty(prhs[4])) {
        if (!mxIsDouble(prhs[4]) || (int)mxGetNumberOfElements(prhs[4]) != nin * nin)
            raise_text("BadCorrelation", "Correlation", "the matrix must be square with one row for each argument", 0, 0);
        for (i = 0; i < nin; i++)
            for (j = 0; j < nin; j++) corr[i * nin + j] = mxGetPr(prhs[4])[i + j * nin];
        with_corr = 1;
        uncertain = 1;
    }
    if (!mxIsEmpty(prhs[5])) key = text_of(prhs[5], "Calibration");
    if (key == 0 || !*key) key = (char *)f->default_key;
    memset(&c, 0, sizeof c);
    c.settings = copy_settings(prhs[6]);
    c.key = key ? key : "";
    c.key_len = key ? strlen(key) : 0;
    c.corr = with_corr ? corr : 0;
    if (f->needs_key && c.key_len == 0)
        raise_text("UnknownSet", "Calibration", "a calibration key is required", 0, 0);
    plhs[0] = mxCreateNumericArray(2, dims, mxDOUBLE_CLASS, mxREAL);
    plhs[1] = mxCreateNumericArray(2, dims, mxDOUBLE_CLASS, mxREAL);
    warn = mxCreateCellArray(2, dims);
    ov = mxGetPr(plhs[0]);
    os = mxGetPr(plhs[1]);
    if (f->nout == 2) {
        plhs[3] = mxCreateNumericArray(2, dims, mxDOUBLE_CLASS, mxREAL);
        plhs[4] = mxCreateNumericArray(2, dims, mxDOUBLE_CLASS, mxREAL);
        ovi = mxGetPr(plhs[3]);
        osi = mxGetPr(plhs[4]);
    } else {
        plhs[3] = mxCreateDoubleMatrix(0, 0, mxREAL);
        plhs[4] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    for (k = 0; k < n; k++) {
        int st;
        const char *w = "";
        for (i = 0; i < nin; i++) {
            double v = val[i][nv[i] == 1 ? 0 : k];
            double e = sd[i][ns[i] == 1 ? 0 : k];
            c.v[i] = v; c.e[i] = e; c.m[i].value = v; c.m[i].std_dev = e;
        }
        memset(&c.d, 0, sizeof c.d);
        if (!uncertain && f->plain) {
            st = f->plain(&c);
            if (st) raise(st, &c.d, n > 1 ? (long)k + 1 : 0);
            ov[k] = c.o[0]; os[k] = 0.0;
            if (ovi) { ovi[k] = c.o[1]; osi[k] = 0.0; }
        } else {
            if (with_corr && !f->prop) raise_text("Unavailable", "Correlation", "no correlation form", 0, 0);
            st = with_corr ? f->prop(&c) : f->u(&c);
            if (st) raise(st, &c.d, n > 1 ? (long)k + 1 : 0);
            ov[k] = c.u[0].value; os[k] = c.u[0].std_dev;
            if (ovi) { ovi[k] = c.u[1].value; osi[k] = c.u[1].std_dev; }
            w = warning_text(&c.u[0], wbuf, sizeof wbuf);
        }
        mxSetCell(warn, k, mxCreateString(w));
    }
    plhs[2] = warn;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char *name;
    (void)nlhs;
    if (nrhs < 1) raise_text("BadArgument", "name", "a name is needed", 0, 0);
    name = text_of(prhs[0], "name");
    init();
    if (!strncmp(name, "settings_", 9)) settings_call(name, plhs, nrhs, prhs);
    else if (!strcmp(name, "env")) env_call(plhs);
    else if (record_call(name, plhs, nrhs, prhs)) return;
    else function_call(plhs, nrhs, prhs);
}
