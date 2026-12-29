function text = settings_yaml(s)
%SETTINGS_YAML  The settings s as YAML text. settings_apply_yaml reads this text back.
  text = ricemath_edl_mex('settings_yaml', s);
end
