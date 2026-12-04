function result = divisor_sigma(k, n)
    % DIVISOR_SIGMA Sum of k-th powers of positive divisors, checked in u64.
    % Usage: result = ricemath.sequences.divisor_sigma(k, n);
    % Inputs (k, n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('divisor_sigma', k, n);
end
