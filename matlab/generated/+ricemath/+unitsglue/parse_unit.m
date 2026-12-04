function result = parse_unit(text)
% PARSE_UNIT Call the C parse_unit operation.
% result = ricemath.unitsglue.parse_unit(text)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('parse_unit', text);
end
