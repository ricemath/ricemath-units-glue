function test_shapes()
    % Given native Rust results, when formatting vectors, then bytes match exactly.
    % Copyright (c) 2026 Kevin J. Rice
    % Expected bits come from one Rust fixture_results run made by the gate.
    pattern = '(?m)^R\texact\t8\t[^\t]*\t([^\t]*)\t([^\t]*)\t0\t[^\n]*';
    rows = regexp(fileread(getenv('RICEMATH_UNITS_GLUE_RESULTS')), pattern, 'tokens');
    assert(~isempty(rows));
    for row = rows
        args = hex_values(row{1}{1});
        expected = uint8(hex_values(row{1}{2}));
        inputs = {int32(args(1:7)), args(1:7)'};
        if all(double(single(args(1:7))) == args(1:7))
            inputs{end + 1} = single(args(1:7));
        end
        for dims = inputs
            actual = ricemath.unitsglue.format_base(dims{1});
            assert(isa(actual, 'uint8'));
            assert(actual, expected(:));
            assert(size(actual), [numel(expected), 1]);
        end
    end
    % Given the Rust signature run, when copying rows, then every output bit matches.
    pattern = '(?m)^R\texact\t14\t[^\t]*\t([^\t]*)\t([^\t]*)\t0\t[^\n]*';
    rows = regexp(fileread(getenv('RICEMATH_UNITS_GLUE_RESULTS')), pattern, 'tokens');
    assert(~isempty(rows));
    for row = rows
        args = hex_values(row{1}{1});
        expected = hex_values(row{1}{2});
        klen = args(1);
        flen = args(klen + 2);
        krate = char(args(2:klen + 1));
        name = char(args(klen + 3:klen + flen + 2));
        variant = char(args(klen + flen + 3:end));
        actual = ricemath.unitsglue.arguments(krate, name, variant, expected(1));
        values = numel(actual);
        for index = 1:numel(actual)
            values = [values, argument_values(actual(index))];
        end
        assert(typecast(values, 'uint64'), typecast(expected, 'uint64'));
    end
end

function values = argument_values(row)
    % Encode the C argument struct in the native Rust run's public result layout.
    % Copyright (c) 2026 Kevin J. Rice
    unit = row.unit;
    values = [double(row.role), double(unit.exponents), double(unit.pi)];
    for name = {'factor_num', 'factor_den', 'offset_num', 'offset_den'}
        part = unit.(name{1});
        hi = typecast(part.hi, 'uint64');
        mask = uint64(2^32 - 1);
        values = [values, double([bitand(part.lo, mask), bitshift(part.lo, -32), ...
                                  bitand(hi, mask), bitshift(hi, -32)])];
    end
    values(end + 1) = double(unit.value);
    for name = {'krate', 'function', 'variant', 'name', 'stated', 'expression'}
        text = row.(name{1});
        values = [values, numel(text), double(text)];
    end
end

function values = hex_values(text)
    % Decode the native Rust run's bits without decimal conversion.
    % Copyright (c) 2026 Kevin J. Rice
    parts = strsplit(text, ',');
    bits = cellfun(@(p) bitor(bitshift(uint64(hex2dec(p(1:8))), 32), ...
                              uint64(hex2dec(p(9:16)))), parts);
    values = typecast(bits, 'double');
end

%!test
%! test_shapes();

%!test
%! % Given malformed vectors, when formatting, then the input identifier is thrown.
%! bad = {[], zeros(1, 6), zeros(8, 1), zeros(1, 1, 7), ...
%!        sparse(ones(1, 7)), complex(ones(1, 7), ones(1, 7)), ...
%!        [Inf, zeros(1, 6)], [0.5, zeros(1, 6)], [2^31, zeros(1, 6)]};
%! for value = bad
%!     try
%!         ricemath.unitsglue.format_base(value{1});
%!         error('test:missing', 'Expected an input error');
%!     catch err
%!         assert(strcmp(err.identifier, 'ricemath:unitsglue:invalid_input'));
%!     end
%! end

%!test
%! % Given caller capacity, when copying signature rows, then results form a column.
%! rows = ricemath.unitsglue.arguments('ricemath-psychro', 'calc_from_rel_hum', 'si', 32);
%! assert(isstruct(rows));
%! assert(size(rows, 2), 1);
%! assert(~isempty(rows));
%! for index = 1:numel(rows)
%!     row = rows(index);
%!     expected = ricemath.unitsglue.find_argument(row.krate, row.function, ...
%!                                                row.variant, row.name);
%!     assert(row, expected);
%! end
%! try
%!     ricemath.unitsglue.arguments('ricemath-psychro', 'calc_from_rel_hum', 'si', 0);
%!     error('test:missing', 'Expected a capacity error');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:unitsglue:invalid_input'));
%! end
