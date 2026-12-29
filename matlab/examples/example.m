rate = ricemath.edl.descent_rate(100, 9.80665, 1.225, 40);
printf('descent rate %.4f m/s\n', rate);
[~, u] = ricemath.edl.descent_rate(100, 9.80665, 1.225, 40, 'StdDev', [1 0 0 0]);
printf('with uncertainty %.4f +- %.4f m/s\n', u.value, u.std_dev);
s = ricemath.edl.settings_set(ricemath.edl.settings_default(), 'standard_gravity', 9.81, 0.01);
[v, e] = ricemath.edl.settings_get(s, 'standard_gravity');
printf('standard_gravity %.2f +- %.2f\n', v, e);
try
  ricemath.edl.descent_rate(-1, 9.80665, 1.225, 40);
catch err
  printf('error %s\n', err.identifier);
end
