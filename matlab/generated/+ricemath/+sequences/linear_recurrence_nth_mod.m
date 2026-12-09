function [result, err] = linear_recurrence_nth_mod(varargin)
    % LINEAR_RECURRENCE_NTH_MOD Term of a linear recurrence modulo p.
    % Usage: result = ricemath.sequences.linear_recurrence_nth_mod(coeffs, init, n, p);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'linear_recurrence_nth_mod', varargin{:});
end
