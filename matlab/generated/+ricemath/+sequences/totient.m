function result = totient(n)
    % TOTIENT Euler totient of a positive integer n, in integer counts.
    % Usage: result = ricemath.sequences.totient(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('totient', n);
end
