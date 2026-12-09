% Example of the MATLAB/Octave sequence functions and returned error detail.
% Copyright (c) 2026 Kevin J. Rice
fprintf('fibonacci(10) = %.12g\n', ricemath.sequences.fibonacci(10));
fprintf('binomial(10, 3) = %.12g\n', ricemath.sequences.binomial(10, 3));
fprintf('factorial(6) = %.12g\n', ricemath.sequences.factorial(6));
fprintf('totient(36) = %.12g\n', ricemath.sequences.totient(36));
fprintf('next_prime(100) = %.12g\n', ricemath.sequences.next_prime(100));
[result, err] = ricemath.sequences.totient(0);
fprintf('totient(0): code=%.12g kind=%s field=%s reason=%s\n', ...
        err.code, err.kind_name, err.field, err.reason);
