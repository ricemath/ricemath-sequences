function result = pyramidal(s, n)
    % PYRAMIDAL The n-th s-gonal pyramidal number, checked in u64.
    % Usage: result = ricemath.sequences.pyramidal(s, n);
    % Inputs (s, n): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('pyramidal', s, n);
end
