function result = polygonal_index(s, x)
    % POLYGONAL_INDEX Index of x among s-gonal numbers; found is 1 with the index in out, else 0 and out is 0.
    % Usage: result = ricemath.sequences.polygonal_index(s, x);
    % Inputs (s, x): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('polygonal_index', s, x);
end
