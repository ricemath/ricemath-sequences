function [result, err] = bernoulli(varargin)
    % BERNOULLI Bernoulli number B(n) as numerator and denominator; work holds 2 (n + 1) u128 entries.
    % Usage: result = ricemath.sequences.bernoulli(n);
    % Inputs: n, a whole number from 0 up; the work memory is made here.
    % Output: double column [numerator; denominator], reduced, denominator positive.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'bernoulli', varargin{:});
end
