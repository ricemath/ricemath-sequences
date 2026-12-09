function [result, err] = inverse_binomial_transform(varargin)
    % INVERSE_BINOMIAL_TRANSFORM Inverse binomial transform of a; writes `a_len` values to `out`.
    % Usage: result = ricemath.sequences.inverse_binomial_transform(a);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'inverse_binomial_transform', varargin{:});
end
