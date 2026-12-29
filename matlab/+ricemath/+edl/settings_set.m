function s = settings_set(s, key, value, std_dev)
%SETTINGS_SET  Set one number of settings s: settings_set(s, key, value [, std_dev]).
  if nargin < 4
    std_dev = 0;
  end
  s = ricemath_edl_mex('settings_set', s, key, value, std_dev);
end
