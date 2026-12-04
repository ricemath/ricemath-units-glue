function result = format_base(d)
% FORMAT_BASE Call the C format_base operation.
% result = ricemath.unitsglue.format_base(d)
% Inputs: d is a real seven-element int32 exponent vector (row or column).
% Outputs: uint8 column of base-form bytes, without a trailing zero.
% Errors: ricemath:unitsglue:<C kind name>, with the C detail text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_call('format_base', d);
end
