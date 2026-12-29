function [s, n] = settings_apply_yaml(s, text)
%SETTINGS_APPLY_YAML  Apply YAML text to settings s. n is the number of values that were set.
  [s, n] = ricemath_edl_mex('settings_apply_yaml', s, text);
end
