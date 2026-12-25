function [result, err] = ricemath_unitsglue_call(name, varargin)
    % Call the gateway, format core errors, and assemble broadcast results.
    % Copyright (c) 2026 Kevin J. Rice
    if strcmp(name, 'convert_text') && isstruct(varargin{1}) && ...
            isfield(varargin{1}, 'std_dev')
        % A struct with the fields value and std_dev takes the measured conversion.
        measured = varargin{1};
        [result, err] = ricemath_unitsglue_mex('convert_text_u', measured.value, ...
                                               measured.std_dev, varargin{2:end});
    else
        [result, err] = ricemath_unitsglue_mex(name, varargin{:});
    end
    if ~isempty(err)
        err.message = error_message(err, name, varargin);
        if nargout < 2
            error(['ricemath:unitsglue:', err.kind_name], '%s', err.message);
        end
        return
    end
    if iscell(result) && ~strcmp(name, 'functions')
        if numel(result) == 1
            result = result{1};
        elseif ~isempty(result) && ~ischar(result{1})
            result = reshape([result{:}], size(result));
        end
    end
end

function message = error_message(err, name, args)
    % Render the Rust Display wording from the C detail and original arguments.
    % Copyright (c) 2026 Kevin J. Rice
    switch err.kind_name
        case 'invalid_input'
            message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'syntax'
            message = sprintf('syntax error at byte %u: %s', err.index, err.reason);
        case 'unknown_unit'
            message = sprintf('unknown unit at byte %u', err.index);
        case 'prefix_not_allowed'
            message = sprintf('the unit at byte %u takes no prefix', err.index);
        case 'affine_in_compound'
            message = sprintf(['the affine unit at byte %u is in a compound expression ', ...
                               '(use delta_degC or delta_degF)'], err.index);
        case 'dimension_mismatch'
            if strcmp(name, 'convert_text')
                from = ricemath.unitsglue.parse_unit(args{2});
                to = ricemath.unitsglue.parse_unit(args{3});
            else
                from = args{end - 1};
                to = args{end};
                if strcmp(name, 'check_argument')
                    from = from.unit;
                end
            end
            left = reshape(1:numel(from), size(from)) + zeros(size(to));
            right = reshape(1:numel(to), size(to)) + zeros(size(from));
            for index = 1:numel(left)
                a = from(left(index)).exponents;
                b = to(right(index)).exponents;
                if ~isequal(a, b)
                    break
                end
            end
            message = sprintf('dimension mismatch: %s and %s', ...
                              dimension_text(a), dimension_text(b));
        otherwise
            message = ['no value: ', err.reason];
    end
end

function text = dimension_text(dims)
    % Format the seven integer exponents as Rust's debug array.
    % Copyright (c) 2026 Kevin J. Rice
    text = ['[', strjoin(arrayfun(@(x) sprintf('%.17g', x), double(dims), ...
                                  'UniformOutput', false), ', '), ']'];
end
