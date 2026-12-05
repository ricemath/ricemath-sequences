function result = next_prime(n)
    % NEXT_PRIME Smallest prime strictly greater than n.
    % Usage: result = ricemath.sequences.next_prime(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('next_prime', n);
end
