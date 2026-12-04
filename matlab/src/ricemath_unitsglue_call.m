function result = ricemath_unitsglue_call(name, varargin)
    % Call the gateway and assemble its scalar results with the broadcast shape.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_mex(name, varargin{:});
    if iscell(result) && ~strcmp(name, 'functions')
        if numel(result) == 1
            result = result{1};
        elseif ~isempty(result) && ~ischar(result{1})
            result = reshape([result{:}], size(result));
        end
    end
end
