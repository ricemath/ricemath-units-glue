function [result, err] = find_argument(krate, function_name, variant, name)
% FIND_ARGUMENT Call the C find_argument operation.
% result = ricemath.unitsglue.find_argument(krate, function_name, variant, name)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% [result, err] returns C status details without throwing; err is empty on success.
% Errors: ricemath:unitsglue:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_unitsglue_call('find_argument', krate, function_name, variant, name);
    if nargout < 2 && ~isempty(err)
        error(['ricemath:unitsglue:', err.kind_name], '%s', err.message);
    end
end
