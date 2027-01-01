function test_table()
    % Given shared scalar data, when replayed as a table, then the value agrees.
    % Copyright (c) 2026 Kevin J. Rice
    rows = fileread(fullfile('tests', 'data', 'plain_api.tsv'));
    pattern = 'convert_text\(([^_]+)_f64, "mi/h", "m/s"\)\tOk\(([^)]+)\)';
    row = regexp(rows, pattern, 'tokens', 'once');
    assert(~isempty(row));
    got = ricemath_unitsglue_convert_table(str2double(row{1}), {'mi/h'}, 'm/s');
    assert(abs(got.values - str2double(row{2})) < 1e-14);
    assert(got.status, int32(0));
    assert(got.converted, 1);
    assert(got.failed, 0);
    assert(isnan(got.first_failed));
    % Given mixed rows, when converted, then failures remain local with zero-based indices.
    got = ricemath_unitsglue_convert_table([32, 1, 2, 300], {'degF', 'kg', 'xyz', 'K'}, 'K');
    assert(got.converted, 2);
    assert(got.failed, 2);
    assert(got.first_failed, 1);
    assert(all(isnan(got.values(2:3))));
    got = ricemath_unitsglue_convert_table([], {}, 'm');
    assert(isempty(got.values));
    try
        ricemath_unitsglue_convert_table(1, {}, 'm');
        error('test:missing', 'Expected a length error');
    catch err
        assert(strcmp(err.identifier, 'ricemath:unitsglue:invalid_input'));
    end
end

%!test
%! test_table();
