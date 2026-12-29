function s = settings_from_env()
%SETTINGS_FROM_ENV  The default settings with the variables RICEMATH_EDL_* applied.
  s = ricemath.edl.settings_default();
  s = ricemath.edl.settings_apply_env_text(s, ricemath_edl_mex('env'));
end
