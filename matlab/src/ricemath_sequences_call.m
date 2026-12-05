function result = ricemath_sequences_call(name, varargin)
    % RICEMATH_SEQUENCES_CALL Convert real inputs to double and broadcast their shapes.
    % Usage: result = ricemath_sequences_call(name, inputs...); inputs have integer units.
    % Output: double array or C-field struct. Errors: ricemath:sequences:invalid_input.
    % Copyright (c) 2026 Kevin J. Rice
    vector_form = ~isempty(regexp(name, ...
        '(_into$|_transform$|^berlekamp_massey$|^guess_linear_recurrence$|^linear_recurrence_)', ...
        'once'));
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isnumeric(value) || islogical(value)) || ~isreal(value) || issparse(value)
            error('ricemath:sequences:invalid_input', 'Inputs must be full real numeric arrays');
        end
        varargin{index} = double(value);
        if ~vector_form
            shape = bsxfun(@plus, shape, zeros(size(value)));
        end
    end
    if ~vector_form
        for index = 1:numel(varargin)
            varargin{index} = bsxfun(@plus, varargin{index}, shape);
        end
    end
    result = ricemath_sequences_mex(name, varargin{:});
end
