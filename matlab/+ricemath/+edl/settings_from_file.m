function s = settings_from_file(path)
%SETTINGS_FROM_FILE  The default settings with the YAML file at path applied. An error names the file.
  text = fileread(path);
  s = ricemath.edl.settings_default();
  try
    s = ricemath.edl.settings_apply_yaml(s, text);
  catch err
    error(err.identifier, '%s: %s', path, err.message);
  end
end
