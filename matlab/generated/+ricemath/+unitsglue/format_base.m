function [result, err] = format_base(d, buf_cap)
% FORMAT_BASE Call the C format_base operation.
% result = ricemath.unitsglue.format_base(d, buf_cap)
% Inputs: d is a real seven-element int32 vector; optional buf_cap defaults to 111.
% Outputs: uint8 column of base-form bytes, without a trailing zero.
% [result, err] returns C status details without throwing; err is empty on success.
% Errors: ricemath:unitsglue:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice

    if nargin < 2; buf_cap = 111; end
    [result, err] = ricemath_unitsglue_call('format_base', d, buf_cap);
    if nargout < 2 && ~isempty(err)
        error(['ricemath:unitsglue:', err.kind_name], '%s', err.message);
    end
end
