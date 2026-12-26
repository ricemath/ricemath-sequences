function [result, err] = abc_quality(varargin)
    % ABC_QUALITY Quality of the abc triple: ln(c) / ln(radical(a b c)).
    % Usage: result = ricemath.sequences.abc_quality(a, b, c);
    % Inputs (a, b, c): real integer counts/indices, dimensionless; broadcast.
    % Output: double array, or struct with C fields out and found.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'abc_quality', varargin{:});
end
