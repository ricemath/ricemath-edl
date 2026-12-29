function settings_set_default(s)
%SETTINGS_SET_DEFAULT  Use s when a call gets no 'Settings' option. Call it with no argument to reset.
  if nargin < 1
    s = ricemath.edl.settings_default();
  end
  ricemath_edl_mex('settings_set_default', s);
end
