function result = fibonacci_into(out_len)
    % FIBONACCI_INTO Fills `out` with the first `out_len` Fibonacci numbers.
    % Usage: result = ricemath.sequences.fibonacci_into(out_len);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('fibonacci_into', out_len);
end
