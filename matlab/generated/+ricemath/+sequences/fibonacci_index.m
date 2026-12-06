function [result, err] = fibonacci_index(varargin)
    % FIBONACCI_INDEX Index of x among Fibonacci numbers; found is 1 with the index in out, else 0 and out is 0.
    % Usage: result = ricemath.sequences.fibonacci_index(x);
    % Inputs (x): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'fibonacci_index', varargin{:});
end
