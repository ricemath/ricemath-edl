function [s, n] = settings_apply_env_text(s, text)
%SETTINGS_APPLY_ENV_TEXT  Apply text of NAME=value lines (a .env text) to settings s.
  [s, n] = ricemath_edl_mex('settings_apply_env_text', s, text);
end
