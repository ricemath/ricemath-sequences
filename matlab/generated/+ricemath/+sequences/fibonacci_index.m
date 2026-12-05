function result = fibonacci_index(x)
    % FIBONACCI_INDEX Index of x among Fibonacci numbers; found is 1 with the index in out, else 0 and out is 0.
    % Usage: result = ricemath.sequences.fibonacci_index(x);
    % Inputs (x): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('fibonacci_index', x);
end
