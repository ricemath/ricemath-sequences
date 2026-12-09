function [result, err] = berlekamp_massey(varargin)
    % BERLEKAMP_MASSEY Shortest recurrence over GF(p); writes coefficients to out and its length to written.
    % Usage: result = ricemath.sequences.berlekamp_massey(seq, p);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'berlekamp_massey', varargin{:});
end
