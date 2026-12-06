function result = linear_recurrence_nth_mod(coeffs, init, n, p)
    % LINEAR_RECURRENCE_NTH_MOD Term of a linear recurrence modulo p.
    % Usage: result = ricemath.sequences.linear_recurrence_nth_mod(coeffs, init, n, p);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('linear_recurrence_nth_mod', coeffs, init, n, p);
end
