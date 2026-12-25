function test_measured()
    % Given the Rust rows of measured conversions, struct calls agree with them.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_UNITS_GLUE_MEASURED');
    assert(~isempty(path), 'RICEMATH_UNITS_GLUE_MEASURED must name measured_results.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    ending = regexp(lines{end}, '^END (\d+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing END count');
    assert(numel(lines) - 1 == str2double(ending{1}));
    differences = 0;
    for line = 1:numel(lines) - 1
        cols = strsplit(lines{line}, "\t");
        measured = struct('value', hex_double(cols{4}), 'std_dev', hex_double(cols{5}));
        [result, err] = ricemath.unitsglue.convert_text(measured, cols{2}, cols{3});
        if strcmp(cols{6}, 'ok')
            same = isempty(err) && strcmp(double_hex(result.value), cols{7}) && ...
                strcmp(double_hex(result.std_dev), cols{8});
        else
            same = ~isempty(err) && ~isempty(strfind(err.message, 'std_dev'));
        end
        differences = differences + ~same;
    end
    assert(differences == 0, 'measured replay differences');
    fprintf('MATLAB measured replay: %d rows, %d differences\n', numel(lines) - 1, differences);
end

function value = hex_double(text)
    % Return the double with the 16 hex digits of its big-endian bits.
    bytes = uint8(hex2dec(reshape(text, 2, [])'));
    value = typecast(flipud(bytes(:)), 'double');
end

function text = double_hex(value)
    % Return the 16 hex digits of the big-endian bits of a double.
    bytes = flipud(typecast(value, 'uint8')(:));
    text = lower(reshape(dec2hex(bytes, 2)', 1, []));
end

%!test
%! test_measured();

%!test
%! % Given std_dev 0, the value has the plain bits and the result is exact.
%! got = ricemath.unitsglue.convert_text(struct('value', 68, 'std_dev', 0), 'degF', 'degC');
%! assert(got.std_dev, 0);
%! assert(got.value, ricemath.unitsglue.convert_text(68, 'degF', 'degC'));

%!test
%! % Given a temperature std_dev, it is scaled and no offset is added.
%! got = ricemath.unitsglue.convert_text(struct('value', 68, 'std_dev', 1.8), 'degF', 'degC');
%! assert(got.std_dev, 1, 1e-12);

%!test
%! % Given a negative, infinite or NaN std_dev, the error names std_dev.
%! for bad = [-1, Inf, NaN]
%!     [~, err] = ricemath.unitsglue.convert_text(struct('value', 1, 'std_dev', bad), 'm', 'km');
%!     assert(~isempty(strfind(err.message, 'std_dev')));
%! end
