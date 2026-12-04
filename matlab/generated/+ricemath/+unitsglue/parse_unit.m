function [result, err] = parse_unit(text)
% PARSE_UNIT Call the C parse_unit operation.
% result = ricemath.unitsglue.parse_unit(text)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% [result, err] returns C status details without throwing; err is empty on success.
% Errors: ricemath:unitsglue:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_unitsglue_call('parse_unit', text);
    if nargout < 2 && ~isempty(err)
        error(['ricemath:unitsglue:', err.kind_name], '%s', err.message);
    end
end
