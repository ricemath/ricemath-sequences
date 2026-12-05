function result = double_factorial(n)
    % DOUBLE_FACTORIAL Double factorial, checked in u64.
    % Usage: result = ricemath.sequences.double_factorial(n);
    % Inputs (n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('double_factorial', n);
end
