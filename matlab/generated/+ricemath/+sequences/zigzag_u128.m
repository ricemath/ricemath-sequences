function [result, err] = zigzag_u128(varargin)
    % ZIGZAG_U128 Zigzag (Euler up/down) number, checked in u128; work holds 2 (n + 1) u128 entries.
    % Usage: result = ricemath.sequences.zigzag_u128(n);
    % Inputs: n, a whole number from 0 up; the work memory is made here.
    % Output: double column with one value.
    % Double conversion rounds integers beyond flintmax.
    % A single struct with uint64 slots uses the exact numbered ABI form.
    % Two outputs return an empty result and C error detail on failure.
    % Errors: ricemath:sequences:<C kind name>, with C detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'zigzag_u128', varargin{:});
end
