function result = big_omega(n)
    % BIG_OMEGA Number of prime factors with multiplicity.
    % Usage: result = ricemath.sequences.big_omega(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('big_omega', n);
end
