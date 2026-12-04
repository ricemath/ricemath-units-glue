function result = symbol_of(u)
% SYMBOL_OF Call the C symbol_of operation.
% result = ricemath.unitsglue.symbol_of(u)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('symbol_of', u);
end
