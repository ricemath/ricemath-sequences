function [result, err] = is_prime_u128(varargin)
    % IS_PRIME_U128 Prime test of an unsigned 128-bit integer: 0 composite (exact), 1 prime (exact), 2 probable prime (Baillie-PSW, no proof).
    % Usage: result = ricemath.sequences.is_prime_u128(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'is_prime_u128', varargin{:});
end
