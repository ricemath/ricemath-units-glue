function result = find_argument(krate, function_name, variant, name)
% FIND_ARGUMENT Call the C find_argument operation.
% result = ricemath.unitsglue.find_argument(krate, function_name, variant, name)
% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.
% Outputs: real arrays or C field structs; integer limbs retain their exact class.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('find_argument', krate, function_name, variant, name);
end
