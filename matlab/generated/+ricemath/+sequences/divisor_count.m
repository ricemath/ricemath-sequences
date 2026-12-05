function result = divisor_count(n)
    % DIVISOR_COUNT Number of positive divisors.
    % Usage: result = ricemath.sequences.divisor_count(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('divisor_count', n);
end
