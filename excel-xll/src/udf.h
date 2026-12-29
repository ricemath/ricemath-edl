/* Shared code of the add-in: the Excel arguments, the calls of the C library and the registration. */
#ifndef RM_UDF_H
#define RM_UDF_H
#include <stddef.h>
#include <stdint.h>

#include "../../capi/include/ricemath_edl.h"
#include "xlcall.h"

#ifdef _WIN32
#define RM_XLL_EXPORT __declspec(dllexport)
#define RM_XLL_CALL __stdcall
#else
#define RM_XLL_EXPORT
#define RM_XLL_CALL
#endif

/* Flags of a plain function. */
#define RM_REQ_KEY 1
#define RM_OPT_KEY 2
#define RM_OPT_SETTINGS 4
#define RM_OUT_FLAG 8
/* Flags of an uncertain function. */
#define RM_U_KEY 1
#define RM_U_SETTINGS 2

#define RM_MAX_ARGS 16
#define RM_SETTINGS_BYTES 8192

typedef int32_t (*rm_plain_fn)(const double *, const uint8_t *, size_t, const rm_edl_settings *, double *, rm_edl_detail_t *);
typedef int32_t (*rm_u_fn)(const double *, const double *, const double *, const uint8_t *, size_t, const rm_edl_settings *,
                           rm_edl_uncertain_t *, double *, rm_edl_detail_t *);

typedef struct {
    const char *name;
    const char *module;
    const char *base;
    int ndbl;
    int nargs;
    int flags;
    const char *arg_names;
    rm_plain_fn fn;
} rm_plain_entry;

typedef struct {
    const char *name;
    const char *module;
    const char *base;
    int ninputs;
    int flags;
    const char *arg_names;
    rm_u_fn fn;
} rm_u_entry;

/* The thunks of the generated file: one for each line of the two lists. */
#define RM_UDF(xl, mod, nm, nd, na, fl, names) \
    int32_t rm_t_##mod##_##nm(const double *, const uint8_t *, size_t, const rm_edl_settings *, double *, rm_edl_detail_t *);
#include "udf_list.h"
#undef RM_UDF
#define RM_UDF_U(xl, mod, nm, ni, fl, names) \
    int32_t rm_u_##mod##_##nm(const double *, const double *, const double *, const uint8_t *, size_t, \
                              const rm_edl_settings *, rm_edl_uncertain_t *, double *, rm_edl_detail_t *);
#include "udf_u_list.h"
#undef RM_UDF_U

extern const rm_plain_entry rm_plain_table[];
extern const size_t rm_plain_count;
extern const rm_u_entry rm_u_table[];
extern const size_t rm_u_count;

LPXLOPER12 rm_xll_call_plain(int index, LPXLOPER12 *args, int nargs);
LPXLOPER12 rm_xll_call_u(int index, LPXLOPER12 *args, int nargs);

/* Settings. `form` is 'y' (YAML text) or 'e' (text of variables). Returns the status of the C library. */
int32_t rm_xll_settings_apply(rm_edl_settings *block, char form, const char *text, size_t len, rm_edl_detail_t *detail);
/* Writes the default settings to `block` (RM_SETTINGS_BYTES bytes) and applies the default of the caller. */
rm_edl_settings *rm_xll_settings_block(void *storage);
/* Registers every function with Excel through the callback. `dll` is the path of the add-in. Returns 1 on success. */
int rm_xll_register_all(const char *dll);
/* The maximum text size of a cell. */
#define RM_CELL_MAX 32767

/* Sets the callback into Excel (the host test uses this). */
void rm_xll_set_excel12v(rm_excel12v_fn fn);

/* The text of the error cell for a status of the C library: #NUM! or #VALUE!. */
int rm_xll_error_for_status(int32_t status);
/* The UTF-8 text of an XLOPER12 string; returns the length or -1 when it is not a string. */
long rm_xll_utf8(const XLOPER12 *x, char *out, size_t cap);
/* The result of the last call that was a text. The pointer stays valid up to the next call. */
void rm_xll_clear_default(void);

/* Settings functions (hand written). */
RM_XLL_EXPORT LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_DEFAULTS(void);
RM_XLL_EXPORT LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_FROM_FILE(LPXLOPER12 path);
RM_XLL_EXPORT LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_FROM_ENV(void);
RM_XLL_EXPORT LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_SET_DEFAULT(LPXLOPER12 text);
RM_XLL_EXPORT LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_YAML(LPXLOPER12 settings);
RM_XLL_EXPORT LPXLOPER12 RM_XLL_CALL RM_EDL_SETTINGS_DESCRIBE(LPXLOPER12 key);
#endif
