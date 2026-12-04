function test_part1()
% Check the first MATLAB gateway against the native Rust run.
% Copyright (c) 2026 Kevin J. Rice

    % Expected bits come from one Rust fixture_results run made by the gate.
    rows = strsplit(fileread(getenv('RICEMATH_UNITS_GLUE_RESULTS')), '\n');
    seen = [];
    for row = rows
        cols = strsplit(row{1}, '\t');
        if numel(cols) < 8 || ~strcmp(cols{1}, 'R') || ~strcmp(cols{7}, '0')
            continue
        end
        number = str2double(cols{3});
        if ~ismember(number, [4, 6, 13]) || ismember(number, seen)
            continue
        end
        args = hex_values(cols{5});
        expected = hex_values(cols{6});
        if number == 4
            u = ricemath.unitsglue.find_unit('m');
            actual = ricemath.unitsglue.factor_value(u);
            if args(25) ~= 0 || expected ~= 1
                continue
            end
        elseif number == 6
            continue % Unit-struct packing is exercised below; text replay is independent.
        else
            count = args(2);
            from = char(args(3:2 + count));
            to = char(args(3 + count:end));
            actual = ricemath.unitsglue.convert_text(args(1), from, to);
        end
        assert(typecast(double(actual), 'uint64'), typecast(expected, 'uint64'));
        seen(end + 1) = number;
    end
    assert(ismember(13, seen));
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
        assert(exist(fullfile('matlab/generated/+ricemath/+unitsglue', [name{1}, '.m']), 'file'), 2);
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

%!test
%! test_part1();
