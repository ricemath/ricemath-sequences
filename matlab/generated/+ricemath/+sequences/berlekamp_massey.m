function result = berlekamp_massey(seq, p)
    % BERLEKAMP_MASSEY Shortest recurrence over GF(p); writes coefficients to out and its length to written.
    % Usage: result = ricemath.sequences.berlekamp_massey(seq, p);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('berlekamp_massey', seq, p);
end
