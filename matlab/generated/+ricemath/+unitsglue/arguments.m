function [result, err] = arguments(krate, function_name, variant, buf_cap)
% ARGUMENTS Call the C arguments operation.
% result = ricemath.unitsglue.arguments(krate, function_name, variant, buf_cap)
% Inputs: krate/function_name/variant are text; buf_cap is caller row capacity.
% Outputs: column of argument structs; buf_cap must hold the complete result.
% [result, err] returns C status details without throwing; err is empty on success.
% Errors: ricemath:unitsglue:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_unitsglue_call('arguments', krate, function_name, variant, buf_cap);
    if nargout < 2 && ~isempty(err)
        error(['ricemath:unitsglue:', err.kind_name], '%s', err.message);
    end
end
