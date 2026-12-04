function [result, err] = convert_exact(value, from, to)
% CONVERT_EXACT Call the C convert_exact operation.
% result = ricemath.unitsglue.convert_exact(value, from, to)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_unitsglue_call('convert_exact', value, from, to);
    if nargout < 2 && ~isempty(err)
        error(['ricemath:unitsglue:', err.kind_name], '%s', err.message);
    end
end
