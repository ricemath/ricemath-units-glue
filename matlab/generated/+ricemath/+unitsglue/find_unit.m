function result = find_unit(symbol)
% FIND_UNIT Call the C find_unit operation.
% result = ricemath.unitsglue.find_unit(symbol)
% Inputs: real arrays or C field structs; unit arguments carry SI dimensions.
% Text inputs are UTF-8 unit expressions or signature names; exponents are unitless.
% Outputs: real arrays or structs with the C field names and exact integer limbs.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('find_unit', symbol);
end
