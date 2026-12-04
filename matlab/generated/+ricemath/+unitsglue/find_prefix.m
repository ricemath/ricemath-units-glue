function result = find_prefix(symbol)
% FIND_PREFIX Call the C find_prefix operation.
% result = ricemath.unitsglue.find_prefix(symbol)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('find_prefix', symbol);
end
