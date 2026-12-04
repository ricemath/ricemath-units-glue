function test_part1()
    % Check the first MATLAB gateway against the native Rust run.
    % Copyright (c) 2026 Kevin J. Rice

    % Expected bits come from one Rust fixture_results run made by the gate.
    rows = strsplit(fileread(getenv('RICEMATH_UNITS_GLUE_RESULTS')), '\n');
    seen = [];
    for row = rows
        cols = strsplit(row{1}, '\t');
        if numel(cols) < 8 || ~strcmp(cols{1}, 'R') || ~strcmp(cols{7}, '0') || ...
                 ~strcmp(cols{2}, 'f64')
            continue
        end
        number = str2double(cols{3});
        if ~ismember(number, [4, 6, 13]) || ismember(number, seen)
            continue
        end
        args = hex_values(cols{5});
        expected = hex_values(cols{6});
        if number == 4
            actual = ricemath.unitsglue.factor_value(unit_arg(args));
        elseif number == 6
            actual = ricemath.unitsglue.convert(args(1), unit_arg(args(2:26)), ...
                                                unit_arg(args(27:51)));
        else
            count = args(2);
            from = char(args(3:2 + count));
            to = char(args(3 + count:end));
            actual = ricemath.unitsglue.convert_text(args(1), from, to);
        end
        assert(typecast(double(actual), 'uint64'), typecast(expected, 'uint64'));
        seen(end + 1) = number;
    end
    assert(sort(seen), [4, 6, 13]);
    m = ricemath.unitsglue.find_unit('m');
    assert(ricemath.unitsglue.convert([1, 2; 3, 4], m, m), [1, 2; 3, 4]);
    assert(ricemath.unitsglue.convert_text(single([1; 2]), 'm', 'm'), single([1; 2]));
    assert(size(ricemath.unitsglue.power(repmat(m, 2, 1), [1, 2, 3])), [2, 3]);
    try
        ricemath.unitsglue.convert_text(1, 'm', 's');
        error('test:missing', 'Expected a dimension error');
    catch err
        assert(strcmp(err.identifier, 'ricemath:unitsglue:dimension_mismatch'));
    end
    version = regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(ricemath.unitsglue.version(), version{1}));
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names), '\n')
        path = fullfile('matlab/generated/+ricemath/+unitsglue', [name{1}, '.m']);
        assert(exist(path, 'file'), 2);
    end
end

function values = hex_values(text)
    % Decode Rust hexadecimal double bits without rounding through decimal text.
    % Copyright (c) 2026 Kevin J. Rice

    parts = strsplit(text, ',');
    bits = cellfun(@(p) bitor(bitshift(uint64(hex2dec(p(1:8))), 32), ...
                              uint64(hex2dec(p(9:16)))), parts);
    values = typecast(bits, 'double');
end

function u = unit_arg(args)
    % Decode the native run's exact unit limbs into C field structs.
    % Copyright (c) 2026 Kevin J. Rice

    u = struct('exponents', int32(args(1:7)), 'pi', int32(args(8)), 'value', 0);
    names = {'factor_num', 'factor_den', 'offset_num', 'offset_den'};
    for j = 1:4
        limbs = uint64(args(9 + (j - 1) * 4:12 + (j - 1) * 4));
        u.(names{j}) = struct('lo', bitor(limbs(1), bitshift(limbs(2), 32)), ...
                              'hi', typecast(bitor(limbs(3), bitshift(limbs(4), 32)), 'int64'));
    end
end

%!test
%! test_part1();
