function [result, err] = stirling1(varargin)
    % STIRLING1 Unsigned Stirling number of the first kind, checked in u64.
    % Usage: result = ricemath.sequences.stirling1(n, k);
    % Inputs (n, k): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'stirling1', varargin{:});
end
