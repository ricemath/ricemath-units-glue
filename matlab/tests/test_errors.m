function test_errors()
    % Given each fixture error kind, both call forms preserve its details.
    % Copyright (c) 2026 Kevin J. Rice
    inputs = {{'root', ricemath.unitsglue.find_unit('m'), 0}, ...
              {'parse_unit', 'm^'}, {'parse_unit', 'unknown'}, ...
              {'parse_unit', 'kft'}, {'parse_unit', 'degC*m'}, ...
              {'convert_text', 1, 'm', 's'}, {'parse_unit', 'Qm^2'}};
    kinds = {'invalid_input', 'syntax', 'unknown_unit', 'prefix_not_allowed', ...
             'affine_in_compound', 'dimension_mismatch', 'no_value'};
    for index = 1:numel(inputs)
        args = inputs{index};
        fun = str2func(['ricemath.unitsglue.', args{1}]);
        [result, err] = fun(args{2:end});
        assert(isempty(result));
        assert(strcmp(err.kind_name, kinds{index}));
        assert(double(bitand(err.status, 255)), index);
        assert(~isempty(err.message));
        assert(isfield(err, 'field') && isfield(err, 'reason'));
        assert(err.position, floor(double(err.status) / 256) - 1);
        assert(isfield(err, 'index'), ismember(index, 2:5));
        try
            fun(args{2:end});
            error('test:missing', 'Expected a C status exception');
        catch thrown
            assert(strcmp(thrown.identifier, ['ricemath:unitsglue:', kinds{index}]));
            assert(strcmp(thrown.message, err.message));
        end
    end
    [result, err] = ricemath.unitsglue.convert_text(1, 'm', 'm');
    assert(result, 1);
    assert(isempty(err));
    [result, err] = ricemath.unitsglue.parse_unit('m^');
    assert(isempty(result));
    assert(err.index, uint64(2));
    assert(strcmp(err.message, ['syntax error at byte 2: ', err.reason]));
    [result, err] = ricemath.unitsglue.root(ricemath.unitsglue.find_unit('m'), 0);
    assert(err.status, int32(513));
    assert(strcmp(err.field, 'n'));
    assert(strcmp(err.message, 'invalid input n: must be 1 or greater'));
    m = ricemath.unitsglue.find_unit('m');
    s = ricemath.unitsglue.find_unit('s');
    [result, err] = ricemath.unitsglue.convert(1, [m, s], m);
    assert(isempty(result));
    assert(strcmp(err.message, ...
                  'dimension mismatch: [0, 0, 1, 0, 0, 0, 0] and [0, 1, 0, 0, 0, 0, 0]'));
    [result, err] = ricemath.unitsglue.convert_text([1, NaN, 2], 'm', 'm');
    assert(isempty(result) && strcmp(err.kind_name, 'invalid_input'));
end

%!test
%! test_errors();
