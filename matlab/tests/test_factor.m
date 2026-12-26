function test_factor()
    % TEST_FACTOR Check the prime test, radical and abc quality against known values.
    % Usage: test('test_factor'); no inputs or outputs; assertions report errors.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given small numbers, when is_prime_u128 runs, then 0 is composite and 1 is prime.
%! assert(ricemath.sequences.is_prime_u128(97), 1);
%! assert(ricemath.sequences.is_prime_u128(91), 0);

%!test
%! % Given 360 = 2^3 3^2 5, when radical runs, then the result is 2 3 5 = 30.
%! assert(ricemath.sequences.radical(360), 30);
%! assert(ricemath.sequences.radical(1), 1);

%!test
%! % Given the triple 2, 3^10 109, 23^5, when abc_quality runs,
%! % then it is 1.62991168413 within 1e-10.
%! q = ricemath.sequences.abc_quality(2, 6436341, 6436343);
%! assert(abs(q - 1.62991168413) < 1e-10);

%!test
%! % Given zero, when radical runs with two outputs, then the error is invalid_input.
%! [result, err] = ricemath.sequences.radical(0);
%! assert(isempty(result));
%! assert(~isempty(err));
