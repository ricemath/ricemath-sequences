function [result, err] = divisor_sigma(varargin)
    % DIVISOR_SIGMA Sum of k-th powers of positive divisors, checked in u64.
    % Usage: result = ricemath.sequences.divisor_sigma(k, n);
    % Inputs (k, n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'divisor_sigma', varargin{:});
end
