function result = quotient(a, b)
% QUOTIENT Call the C quotient operation.
% result = ricemath.unitsglue.quotient(a, b)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('quotient', a, b);
end
