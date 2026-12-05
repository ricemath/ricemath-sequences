function result = distinct_partitions_into(out_len)
    % DISTINCT_PARTITIONS_INTO Fills out with a prefix of distinct partitions.
    % Usage: result = ricemath.sequences.distinct_partitions_into(out_len);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_call('distinct_partitions_into', out_len);
end
