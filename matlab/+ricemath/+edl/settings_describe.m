function t = settings_describe(s)
%SETTINGS_DESCRIBE  A struct with one entry for each setting: key, unit, citation, value, std_dev.
%   value is NaN for a setting that names a set of numbers.
  [k, u, c, v, e] = ricemath_edl_mex('settings_describe', s);
  t = struct('key', k, 'unit', u, 'citation', c, 'value', num2cell(v), 'std_dev', num2cell(e));
end
