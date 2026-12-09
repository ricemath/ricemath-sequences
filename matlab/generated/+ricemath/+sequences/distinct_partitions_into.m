function [result, err] = distinct_partitions_into(varargin)
    % DISTINCT_PARTITIONS_INTO Fills out with a prefix of distinct partitions.
    % Usage: result = ricemath.sequences.distinct_partitions_into(out_len);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'distinct_partitions_into', varargin{:});
end
