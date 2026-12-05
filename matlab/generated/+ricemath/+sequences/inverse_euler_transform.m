function result = inverse_euler_transform(b)
    % INVERSE_EULER_TRANSFORM Inverse Euler transform of b; writes `b.len()` values to `out`.
    % Usage: result = ricemath.sequences.inverse_euler_transform(b);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('inverse_euler_transform', b);
end
