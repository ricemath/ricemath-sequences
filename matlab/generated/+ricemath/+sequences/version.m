function result = version()
    % VERSION Return the core crate version string.
    % Usage: result = ricemath.sequences.version(); no inputs or units.
    % Output: version text. Errors: MEX loading failures.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_sequences_mex('version');
end
