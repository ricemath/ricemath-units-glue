function result = check_argument(argument, unit)
% CHECK_ARGUMENT Call the C check_argument operation.
% result = ricemath.unitsglue.check_argument(argument, unit)
% Inputs: real arrays or C field structs; unit arguments carry SI dimensions.
% Text inputs are UTF-8 unit expressions or signature names; exponents are unitless.
% Outputs: real arrays or structs with the C field names and exact integer limbs.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('check_argument', argument, unit);
end
