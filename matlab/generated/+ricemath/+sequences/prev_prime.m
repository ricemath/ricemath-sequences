function result = prev_prime(n)
    % PREV_PRIME Largest prime strictly less than n.
    % Usage: result = ricemath.sequences.prev_prime(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('prev_prime', n);
end
