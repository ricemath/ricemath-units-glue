function result = ricemath_unitsglue_call(name, varargin)
    % Call the gateway and assemble its scalar results with the broadcast shape.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_unitsglue_mex(name, varargin{:});
    if iscell(result) && ~strcmp(name, 'functions')
        result = reshape([result{:}], size(result));
    end
end
