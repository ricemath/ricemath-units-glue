% Print five calls from different modules and one two-output error.
% Copyright (c) 2026 Kevin J. Rice
foot = ricemath.unitsglue.find_unit('ft');
fprintf('foot factor: %.12g\n', foot.value);
area = ricemath.unitsglue.power(foot, 2);
fprintf('square foot factor: %.12g\n', area.value);
metre = ricemath.unitsglue.find_unit('m');
fprintf('3 ft in m: %.12g\n', ricemath.unitsglue.convert(3, foot, metre));
base = ricemath.unitsglue.format_base(foot.exponents);
fprintf('foot base: %s\n', char(base'));
fprintf('32 degF in degC (single): %.12g\n', ...
        ricemath.unitsglue.convert_text(single(32), 'degF', 'degC'));
[result, err] = ricemath.unitsglue.root(foot, 0);
assert(isempty(result));
fprintf(['root error: status=%.12g kind_name=%s position=%.12g ', ...
         'field=%s reason=%s\n'], double(err.status), err.kind_name, ...
        err.position, err.field, err.reason);
