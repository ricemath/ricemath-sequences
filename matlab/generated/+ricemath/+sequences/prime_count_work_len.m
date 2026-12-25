function [result, err] = prime_count_work_len(varargin)
    % PRIME_COUNT_WORK_LEN Number of u64 work entries that the prime count needs for x.
    % Usage: result = ricemath.sequences.prime_count_work_len(x);
    % Inputs (x): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'prime_count_work_len', varargin{:});
end
