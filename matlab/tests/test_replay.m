function test_replay()
    % Given the Rust transcript, every public wrapper preserves status and bits.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_UNITS_GLUE_RESULTS');
    assert(~isempty(path), 'RICEMATH_UNITS_GLUE_RESULTS must name the Rust transcript');
    lines = strsplit(strtrim(fileread(path)), '\n');
    ending = regexp(lines{end}, '^END (\d+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing END count');
    assert(numel(lines) - 1, str2double(ending{1}));
    names = ricemath_unitsglue_call('functions');
    seen = false(size(names));
    counts = struct('exact', 0, 'f64', 0, 'f32', 0);
    differences = 0;
    rows = textscan(strjoin(lines(1:end - 1), '\n'), '%s%s%s%s%s%s%s%s', ...
                    'Delimiter', '\t', 'Whitespace', '');
    rows = [rows{:}];
    assert(size(rows), [numel(lines) - 1, 8]);
    decoded = hex_values(rows(:, 5:6));
    for line = 1:numel(lines) - 1
        cols = rows(line, :);
        check(strcmp(cols{1}, 'R') && isfield(counts, cols{2}));
        counts.(cols{2}) = counts.(cols{2}) + 1;
        check(str2double(cols{4}) == counts.(cols{2}));
        number = str2double(cols{3}) + 1;
        check(number >= 1 && number <= numel(names));
        seen(number) = true;
        args = decode_inputs(number, decoded{line, 1}, strcmp(cols{2}, 'f32'));
        fun = str2func(['ricemath.unitsglue.', names{number}]);
        [result, err] = fun(args{:});
        status = 0;
        field = '-';
        actual = [];
        if isempty(err)
            actual = encode_output(number, result);
        else
            status = double(err.status);
            if ~isempty(err.field)
                field = err.field;
            end
        end
        expected = decoded{line, 2};
        if status ~= str2double(cols{7}) || ~strcmp(field, cols{8}) || ...
                ~isequal(typecast(actual(:), 'uint64'), typecast(expected(:), 'uint64'))
            differences = differences + 1;
            if differences <= 10
                fprintf('Difference line %d, function %s: status %d/%s, field %s/%s\n', ...
                        line, names{number}, status, cols{7}, field, cols{8});
            end
        end
    end
    fprintf('MATLAB replay: %d exact, %d f64, %d f32; %d rows, %d differences\n', ...
            counts.exact, counts.f64, counts.f32, numel(lines) - 1, differences);
    assert(all(seen), 'Every bound function must have a transcript line');
    assert(all(structfun(@(x) x > 0, counts)));
    assert(differences, 0);
end

function check(condition)
    % Reject malformed rows without formatting assertions on the success path.
    % Copyright (c) 2026 Kevin J. Rice
    if ~condition
        error('test:transcript', 'Malformed Rust transcript row');
    end
end

function values = hex_values(text)
    % Decode all transcript bits together; a dash represents an empty vector.
    % Copyright (c) 2026 Kevin J. Rice
    absent = strcmp(text, '-');
    lengths = (cellfun(@numel, text) + 1) / 17;
    lengths(absent) = 0;
    parts = char(strsplit(strjoin(text(~absent), ','), ','));
    assert(size(parts, 2), 16);
    assert(all(all(ismember(parts, '0123456789abcdef'))));
    bits = bitor(bitshift(uint64(hex2dec(parts(:, 1:8))), 32), ...
                 uint64(hex2dec(parts(:, 9:16))));
    values = reshape(mat2cell(typecast(bits', 'double'), 1, lengths(:)'), size(text));
end

function args = decode_inputs(number, values, narrow)
    % Decode the numbered ABI using its unit, rational, and UTF-8 layouts.
    % Copyright (c) 2026 Kevin J. Rice
    codecs = {'uu', 'uu', 'un', 'un', 'u', 'uu', 'vuu', 'ruu', ...
              'dn', 'u', 't', 't', 't', 'vlt', 'llt', 'lllt', 'au'};
    args = {};
    for codec = codecs{number}
        switch codec
            case {'u', 'a'}
                [item, values] = read_unit(values, narrow);
                if codec == 'a'
                    item = struct('krate', '', 'function', '', 'variant', '', ...
                                  'name', '', 'stated', '', 'expression', '', ...
                                  'role', int32(0), 'unit', item);
                end
            case 'r'
                item = struct('num', read_big(values(1:4)), 'den', read_big(values(5:8)));
                values = values(9:end);
            case 'd'
                item = int32(values(1:7));
                values = values(8:end);
            case {'l', 't'}
                count = numel(values);
                if codec == 'l'
                    count = values(1);
                    values = values(2:end);
                end
                item = native2unicode(uint8(values(1:count)), 'UTF-8');
                values = values(count + 1:end);
            otherwise
                item = values(1);
                values = values(2:end);
                if codec == 'v' && narrow
                    item = single(item);
                end
        end
        args{end + 1} = item;
    end
    check(isempty(values));
    if number == 15
        args{end + 1} = 1024;
    end
end

function [unit, tail] = read_unit(values, narrow)
    % Retain all 128-bit limbs and select precision through the value class.
    % Copyright (c) 2026 Kevin J. Rice
    persistent cache
    if isempty(cache)
        cache = containers.Map();
    end
    key = sprintf('%.0f,', [narrow, values(1:24)]);
    tail = values(26:end);
    if isKey(cache, key)
        unit = cache(key);
        return
    end
    unit = struct('exponents', int32(values(1:7)), 'pi', int32(values(8)), 'value', 0);
    for index = 1:4
        names = {'factor_num', 'factor_den', 'offset_num', 'offset_den'};
        unit.(names{index}) = read_big(values(9 + 4 * (index - 1):12 + 4 * (index - 1)));
    end
    if narrow
        unit.value = single(0);
    end
    cache(key) = unit;
end

function value = read_big(limbs)
    % Join four exact u32 values into the signed high and unsigned low limbs.
    % Copyright (c) 2026 Kevin J. Rice
    limbs = uint64(limbs);
    value = struct('lo', bitor(limbs(1), bitshift(limbs(2), 32)), ...
                   'hi', typecast(bitor(limbs(3), bitshift(limbs(4), 32)), 'int64'));
end

function values = encode_output(number, result)
    % Flatten C results in the native transcript order.
    % Copyright (c) 2026 Kevin J. Rice
    if number == 15
        values = numel(result);
        for index = 1:numel(result)
            values = [values, encode_struct(result(index))];
        end
    elseif isstruct(result)
        values = encode_struct(result);
    elseif ischar(result)
        values = double(unicode2native(result, 'UTF-8'));
    else
        values = double(result(:)');
    end
end

function values = encode_struct(item)
    % Recursive encoding covers exact integers, units, conversions and table rows.
    % Copyright (c) 2026 Kevin J. Rice
    if isfield(item, 'lo')
        high = typecast(item.hi, 'uint64');
        mask = uint64(2^32 - 1);
        values = double([bitand(item.lo, mask), bitshift(item.lo, -32), ...
                         bitand(high, mask), bitshift(high, -32)]);
        return
    end
    if isfield(item, 'exponents')
        names = {'exponents', 'pi', 'factor_num', 'factor_den', ...
                 'offset_num', 'offset_den', 'value'};
    elseif isfield(item, 'ratio')
        names = {'ratio', 'pi', 'zero'};
    elseif isfield(item, 'num')
        names = {'num', 'den'};
    elseif isfield(item, 'role')
        names = {'role', 'unit', 'krate', 'function', 'variant', ...
                 'name', 'stated', 'expression'};
    else
        names = {'exponent', 'symbol', 'name'};
    end
    values = [];
    for index = 1:numel(names)
        value = item.(names{index});
        if isstruct(value)
            value = encode_struct(value);
        elseif ischar(value)
            value = double(unicode2native(value, 'UTF-8'));
            if ~(isfield(item, 'exponent') && index == numel(names))
                value = [numel(value), value];
            end
        end
        values = [values, double(value)];
    end
end

%!test
%! test_replay();

%!test
%! % Given no transcript variable, replay fails with an actionable message.
%! previous = getenv('RICEMATH_UNITS_GLUE_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_UNITS_GLUE_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_UNITS_GLUE_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_UNITS_GLUE_RESULTS', previous);
%! end_unwind_protect
