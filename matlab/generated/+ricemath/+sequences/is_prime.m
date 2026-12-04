function result = is_prime(n)
    % IS_PRIME Primality as `int32_t` zero or one.
    % Usage: result = ricemath.sequences.is_prime(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('is_prime', n);
end
