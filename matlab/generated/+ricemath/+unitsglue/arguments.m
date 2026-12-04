function result = arguments(krate, function_name, variant, buf_cap)
% ARGUMENTS Call the C arguments operation.
% result = ricemath.unitsglue.arguments(krate, function_name, variant, buf_cap)
% Inputs: krate/function_name/variant are text; buf_cap is caller row capacity.
% Outputs: column of argument structs; buf_cap must hold the complete result.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('arguments', krate, function_name, variant, buf_cap);
end
