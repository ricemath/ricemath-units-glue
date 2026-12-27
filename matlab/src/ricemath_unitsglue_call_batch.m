function [results, status, statistics] = ricemath_unitsglue_call_batch(name, varargin)
    % Run a bulk function on a whole array with one call of the C library.
    % Copyright (c) 2026 Kevin J. Rice
    % A unit is its index in the unit table, as a real number; an input with one element is
    % used for every row. A bad row is NaN in each result and its code is in status (int32).
    % A bulk call has no formula of its own: each row uses the plain function.
    %
    % Statistics (the library makes them in the same pass; they describe the results of the
    % formula, not the uncertainty of the inputs; a failed row is counted and left out of the
    % mean, the limits and the histogram). Give them as name-value arguments after the inputs:
    %   'Summary', true            count, failed, mean, std_dev, min_row, min_value,
    %                              max_row, max_value
    %   'Limits', [a b ...]        at most 16 limits: field limits is a matrix
    %                              [limit below at_or_above]
    %   'Histogram', [low high n]  1 to 512 bins: fields counts and edges
    %                              ([low high below above])
    %   'FirstRow', k              the number of the first row of this call in the whole file
    % With one of these, the third output is a cell with one statistics struct for each result;
    % join two of them with ricemath_unitsglue_merge_statistics. Without them the call is
    % the same as before and the third output is empty.
    count = numel(varargin);
    n_in = count;
    options = {'Summary', 'Limits', 'Histogram', 'FirstRow'};
    while n_in >= 2 && ischar(varargin{n_in - 1}) && ...
            any(strcmpi(varargin{n_in - 1}, options))
        n_in = n_in - 2;
    end
    request = struct('summary', false, 'limits', [], 'histogram', []);
    first_row = 0;
    for k = n_in + 1:2:count
        switch lower(varargin{k})
            case 'summary'
                request.summary = logical(varargin{k + 1});
            case 'limits'
                request.limits = varargin{k + 1};
            case 'histogram'
                request.histogram = varargin{k + 1};
            case 'firstrow'
                first_row = varargin{k + 1};
        end
    end
    statistics = {};
    if n_in == count
        [out, err] = ricemath_unitsglue_mex('call_batch', name, varargin{:});
    else
        [out, err] = ricemath_unitsglue_mex('call_batch_stats', name, request, first_row, ...
                                            varargin{1:n_in});
    end
    if ~isempty(err)
        error('ricemath:unitsglue:invalid_input', 'bulk call: %s', err.kind_name);
    end
    if n_in == count
        results = out(1:end - 1);
        status = out{end};
    else
        results = out(1:end - 2);
        status = out{end - 1};
        statistics = out{end};
    end
end
