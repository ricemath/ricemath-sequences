function [result, err] = version()
    % VERSION Return the core crate version string.
    % Usage: result = ricemath.sequences.version(); no inputs or units.
    % Output: version text. Errors: MEX loading failures.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_sequences_call(nargout, 'version');
end
