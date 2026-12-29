function [y, u] = edl_call(name, nout, args, opts)
%EDL_CALL  Shared call of the generated functions. Use the functions of ricemath.edl, not this one.
  p = struct('Settings', [], 'Calibration', '', 'StdDev', [], 'Correlation', []);
  if mod(numel(opts), 2) ~= 0
    error('ricemath:edl:BadArgument', 'BadArgument: options are name-value pairs (argument options)');
  end
  for i = 1:2:numel(opts)
    if ~ischar(opts{i}) || ~isfield(p, opts{i})
      error('ricemath:edl:BadArgument', 'BadArgument: unknown option (argument options)');
    end
    p.(opts{i}) = opts{i + 1};
  end
  n = numel(args);
  sd = p.StdDev;
  if isempty(sd)
    sd = repmat({0}, 1, n);
  elseif isnumeric(sd) && numel(sd) == n
    sd = num2cell(double(sd(:).'));
  elseif ~iscell(sd) || numel(sd) ~= n
    error('ricemath:edl:BadArgument', 'BadArgument: StdDev needs one number for each argument (argument StdDev)');
  end
  for i = 1:n
    args{i} = double(args{i});
    sd{i} = double(sd{i});
  end
  uncertain = nout > 1 || ~isempty(p.StdDev) || ~isempty(p.Correlation);
  [v, s, w, vim, sim] = ricemath_edl_mex(name, double(uncertain), args, sd, p.Correlation, p.Calibration, p.Settings);
  if isempty(vim)
    y = v;
  else
    y = complex(v, vim);
    s = complex(s, sim);
  end
  if nout > 1
    u = struct('value', y, 'std_dev', s);
    u.warning = w;
  end
end
