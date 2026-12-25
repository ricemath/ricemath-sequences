function [result, err] = schroeder_large_u128(varargin)
    % SCHROEDER_LARGE_U128 Large Schroeder number, checked in u128.
    % Usage: result = ricemath.sequences.schroeder_large_u128(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'schroeder_large_u128', varargin{:});
end
