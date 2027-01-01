/* Registration of the .Call entry points. */
#include <R_ext/Rdynload.h>

#include "edl.h"

static const R_CallMethodDef calls[] = {
    {"edl_call", (DL_FUNC)&edl_call, 6},
    {"edl_record", (DL_FUNC)&edl_record, 3},
    {"edl_settings_new", (DL_FUNC)&edl_settings_new, 0},
    {"edl_settings_copy", (DL_FUNC)&edl_settings_copy, 1},
    {"edl_settings_get", (DL_FUNC)&edl_settings_get, 2},
    {"edl_settings_set", (DL_FUNC)&edl_settings_set, 4},
    {"edl_settings_set_fraction", (DL_FUNC)&edl_settings_set_fraction, 4},
    {"edl_settings_set_named", (DL_FUNC)&edl_settings_set_named, 3},
    {"edl_settings_apply_yaml", (DL_FUNC)&edl_settings_apply_yaml, 2},
    {"edl_settings_apply_env_text", (DL_FUNC)&edl_settings_apply_env_text, 2},
    {"edl_settings_apply_env_var", (DL_FUNC)&edl_settings_apply_env_var, 3},
    {"edl_settings_yaml", (DL_FUNC)&edl_settings_yaml, 1},
    {"edl_settings_fingerprint", (DL_FUNC)&edl_settings_fingerprint, 1},
    {"edl_settings_info", (DL_FUNC)&edl_settings_info, 0},
    {NULL, NULL, 0}};

void R_init_ricemathedl(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
