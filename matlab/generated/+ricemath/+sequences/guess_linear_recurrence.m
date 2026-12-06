function [result, err] = guess_linear_recurrence(varargin)
    % GUESS_LINEAR_RECURRENCE Shortest integer linear recurrence; found is 1 with its length in written, else 0 and written is 0.
    % Usage: result = ricemath.sequences.guess_linear_recurrence(seq);
    % Inputs: real integer vectors; prefix functions take a scalar length.
    % Output: double column; guess returns a struct with out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'guess_linear_recurrence', varargin{:});
end
