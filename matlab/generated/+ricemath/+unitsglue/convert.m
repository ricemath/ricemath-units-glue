function result = convert(value, from, to)
% CONVERT Call the C convert operation.
% result = ricemath.unitsglue.convert(value, from, to)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('convert', value, from, to);
end
