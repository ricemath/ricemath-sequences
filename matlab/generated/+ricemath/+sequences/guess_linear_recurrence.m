function result = guess_linear_recurrence(seq)
    % GUESS_LINEAR_RECURRENCE Shortest integer linear recurrence; found is 1 with its length in written, else 0 and written is 0.
    % Usage: result = ricemath.sequences.guess_linear_recurrence(seq);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('guess_linear_recurrence', seq);
end
