function [result, err] = ricemath_sequences_call(outputs, name, varargin)
    % RICEMATH_SEQUENCES_CALL Broadcast numeric inputs or pass exact uint64 slots.
    % Usage: [result, err] = ricemath_sequences_call(nargout, name, inputs...).
    % Output: numeric result or exact slots; err is empty on success.
    % Copyright (c) 2026 Kevin J. Rice
    exact = numel(varargin) == 1 && isstruct(varargin{1}) && isfield(varargin{1}, 'slots');
    if ~exact
        varargin = numeric_inputs(name, varargin);
    end
    [result, err] = ricemath_sequences_mex(name, varargin{:});
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ' err.field ': ' err.reason];
        else
            err.message = [strrep(err.kind_name, '_', ' ') ': ' err.reason];
        end
        if outputs < 2
            error(['ricemath:sequences:' err.kind_name], '%s', err.message);
        end
    end
end

function inputs = numeric_inputs(name, inputs)
    % NUMERIC_INPUTS Convert full real inputs and broadcast scalar function shapes.
    pattern = '(_into$|_transform$|^berlekamp_massey$|^guess_|^linear_recurrence_)';
    vector_form = ~isempty(regexp(name, pattern, 'once'));
    shape = 0;
    for index = 1:numel(inputs)
        value = inputs{index};
        if ~(isnumeric(value) || islogical(value)) || ~isreal(value) || issparse(value)
            error('ricemath:sequences:invalid_input', 'Inputs must be full real numeric arrays');
        end
        inputs{index} = double(value);
        if ~vector_form
            shape = bsxfun(@plus, shape, zeros(size(value)));
        end
    end
    if ~vector_form
        for index = 1:numel(inputs)
            inputs{index} = bsxfun(@plus, inputs{index}, shape);
        end
    end
end
