function result = ricemath_unitsglue_convert_table(values, from, to)
    % Convert double values with individual unit texts to one target unit.
    % from is a cell array of texts, one per value; to is one unit text.
    % result has values (NaN on failure), status, converted, failed,
    % first_failed (zero-based, NaN if absent) and dimension.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_unitsglue_mex('convert_table', values, from, to);
    if ~isempty(err)
        error(['ricemath:unitsglue:', err.kind_name], '%s: %s', err.field, err.reason);
    end
end
