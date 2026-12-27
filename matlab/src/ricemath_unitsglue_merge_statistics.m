function merged = ricemath_unitsglue_merge_statistics(into, other)
    % Join the statistics of two parts (for example two threads or two chunks of a file).
    % Copyright (c) 2026 Kevin J. Rice
    % Both must be the statistics struct of the same result, with the same limits and the same
    % histogram. The counts, the smallest and the largest result agree with one call over the
    % joined input; the last bits of the mean and the standard deviation can differ.
    [merged, err] = ricemath_unitsglue_mex('stats_merge', into, other);
    if ~isempty(err)
        error('ricemath:unitsglue:invalid_input', 'merge statistics: %s', err.kind_name);
    end
end
