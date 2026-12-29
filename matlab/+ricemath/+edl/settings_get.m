function [value, std_dev] = settings_get(s, key)
%SETTINGS_GET  The value and the standard deviation of one number of settings s.
  [value, std_dev] = ricemath_edl_mex('settings_get', s, key);
end
