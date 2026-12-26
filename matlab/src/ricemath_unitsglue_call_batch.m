function [results, status] = ricemath_unitsglue_call_batch(name, varargin)
    % Run a bulk function on a whole array with one call of the C library.
    % Copyright (c) 2026 Kevin J. Rice
    % A unit is its index in the unit table, as a real number; an input with one element is
    % used for every row. A bad row is NaN in each result and its code is in status (int32).
    % A bulk call has no formula of its own: each row uses the plain function.
    [out, err] = ricemath_unitsglue_mex('call_batch', name, varargin{:});
    if ~isempty(err)
        error('ricemath:unitsglue:invalid_input', 'bulk call: %s', err.kind_name);
    end
    results = out(1:end - 1);
    status = out{end};
end
