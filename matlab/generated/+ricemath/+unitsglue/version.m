function [result, err] = version()
% VERSION Return the C library version.
% result = ricemath.unitsglue.version(); no inputs, output is version text.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_unitsglue_call('version');
end
