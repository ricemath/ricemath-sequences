function result = stirling1(n, k)
    % STIRLING1 Unsigned Stirling number of the first kind, checked in u64.
    % Usage: result = ricemath.sequences.stirling1(n, k);
    % Inputs (n, k): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('stirling1', n, k);
end
