function result = inverse_mobius_transform(a)
    % INVERSE_MOBIUS_TRANSFORM Inverse mobius transform of a; writes `a_len` values to `out`.
    % Usage: result = ricemath.sequences.inverse_mobius_transform(a);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('inverse_mobius_transform', a);
end
