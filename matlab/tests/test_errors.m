function test_errors()
    % Given a C error, both output forms must retain its status and details.
    % Copyright (c) 2026 Kevin J. Rice
    metre = ricemath.unitsglue.find_unit('m');
    cases = {
        'root', {metre, 0}, 513, 'invalid_input', 'n', [], ...
        'invalid input n: must be 1 or greater';
        'parse_unit', {'m^'}, 2, 'syntax', '', 2, ...
        'syntax error at byte 2: expected an integer exponent';
        'parse_unit', {'unknown'}, 3, 'unknown_unit', '', 0, ...
        'unknown unit at byte 0';
        'parse_unit', {'kft'}, 4, 'prefix_not_allowed', '', 0, ...
        'the unit at byte 0 takes no prefix';
        'parse_unit', {'degC*m'}, 5, 'affine_in_compound', '', 0, ...
        ['the affine unit at byte 0 is in a compound expression ', ...
         '(use delta_degC or delta_degF)'];
        'convert_text', {1, 'm', 's'}, 6, 'dimension_mismatch', '', [], ...
        'dimension mismatch: [0, 1, 0, 0, 0, 0, 0] and [0, 0, 1, 0, 0, 0, 0]';
        'power', {metre, 100}, 7, 'no_value', '', [], ...
        'no value: an exact result does not fit in its integer type'
    };
    for index = 1:size(cases, 1)
        row = cases(index, :);
        operation = str2func(['ricemath.unitsglue.', row{1}]);
        [result, detail] = operation(row{2}{:});
        assert(isempty(result));
        assert(detail.status, row{3});
        assert(strcmp(detail.kind_name, row{4}));
        assert(strcmp(detail.field, row{5}));
        assert(strcmp(detail.message, row{7}));
        assert(isfield(detail, 'index'), ~isempty(row{6}));
        if ~isempty(row{6})
            assert(detail.index, uint64(row{6}));
        end
        assert(~any(isfield(detail, {'expected', 'found', ...
                                    'expected_value', 'found_value'})));
        try
            result = operation(row{2}{:});
            error('test:missing', 'Expected a C status exception');
        catch failure
            assert(strcmp(failure.identifier, ['ricemath:unitsglue:', row{4}]));
            assert(strcmp(failure.message, row{7}));
        end
    end
    [result, detail] = ricemath.unitsglue.convert_text(1, 'm', 'm');
    assert(result, 1);
    assert(isempty(detail));
end

%!test
%! test_errors();
