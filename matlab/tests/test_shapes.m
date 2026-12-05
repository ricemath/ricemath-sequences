function test_shapes()
    % TEST_SHAPES Check slice/buffer results against one native Rust run.
    % Usage: test('test_shapes'); assertions report failures, no inputs or outputs.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the generated API, all fourteen buffer/slice wrappers must exist.
%! names = {'berlekamp_massey', 'euler_transform', 'inverse_euler_transform', ...
%!          'fibonacci_into', 'guess_linear_recurrence', 'linear_recurrence_nth', ...
%!          'linear_recurrence_nth_mod', 'partitions_into', 'distinct_partitions_into', ...
%!          'primes_into', 'binomial_transform', 'inverse_binomial_transform', ...
%!          'mobius_transform', 'inverse_mobius_transform'};
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+sequences', ...
%!                           [names{index} '.m']), 'file'), 2);
%! end
%!test
%! % Expected outputs below were captured from one native Rust call per function.
%! % Given each new wrapper, when called with a valid input, then its bits match Rust.
%! names = {'euler_transform', 'inverse_euler_transform', 'binomial_transform', ...
%!          'inverse_binomial_transform', 'mobius_transform', 'inverse_mobius_transform'};
%! expected = {[1; 3; 6], [1; 1; 1], [1; 3; 8], [1; 1; 0], [1; 1; 2], [1; 3; 4]};
%! for index = 1:numel(names)
%!     for input = {[1, 2, 3], [1; 2; 3]}
%!         actual = feval(['ricemath.sequences.' names{index}], input{1});
%!         assert(size(actual), [3, 1]);
%!         assert(typecast(actual, 'uint64'), typecast(expected{index}, 'uint64'));
%!     end
%!     assert(size(feval(['ricemath.sequences.' names{index}], [])), [0, 1]);
%!     try
%!         feval(['ricemath.sequences.' names{index}], ones(2));
%!         error('test:missing_error', 'Expected invalid vector length');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:sequences:invalid_input');
%!     end
%! end
%!test
%! % Expected bits from one native Rust call per prefix function.
%! names = {'fibonacci_into', 'partitions_into', 'distinct_partitions_into', 'primes_into'};
%! expected = {[0; 1; 1; 2; 3; 5], [1; 1; 2; 3; 5; 7], ...
%!             [1; 1; 1; 2; 2; 3], [2; 3; 5; 7; 11; 13]};
%! for index = 1:numel(names)
%!     actual = feval(['ricemath.sequences.' names{index}], 6);
%!     assert(size(actual), [6, 1]);
%!     assert(typecast(actual, 'uint64'), typecast(expected{index}, 'uint64'));
%!     assert(size(feval(['ricemath.sequences.' names{index}], 0)), [0, 1]);
%!     for bad = {-1, [1, 2], 0.5, Inf, 2^64}
%!         try
%!             feval(['ricemath.sequences.' names{index}], bad{1});
%!             error('test:missing_error', 'Expected invalid buffer length');
%!         catch fault
%!             assert(fault.identifier, 'ricemath:sequences:invalid_input');
%!         end
%!     end
%! end
%!test
%! % Expected coefficients and terms from one native Rust run, including both recurrences.
%! actual = ricemath.sequences.berlekamp_massey([0, 1, 1, 2, 3, 5], 101);
%! assert(typecast(actual, 'uint64'), typecast([1; 1], 'uint64'));
%! actual = ricemath.sequences.guess_linear_recurrence([0; 1; 1; 2; 3; 5]);
%! assert(actual.found, 1);
%! assert(typecast(actual.out, 'uint64'), typecast([1; 1], 'uint64'));
%! actual = ricemath.sequences.linear_recurrence_nth([1, 1], [0; 1], 12);
%! assert(typecast(actual, 'uint64'), typecast(144, 'uint64'));
%! actual = ricemath.sequences.linear_recurrence_nth_mod([1; 1], [0, 1], 12, 101);
%! assert(typecast(actual, 'uint64'), typecast(43, 'uint64'));
%! bad_calls = {@() ricemath.sequences.berlekamp_massey(ones(2), 101), ...
%!              @() ricemath.sequences.guess_linear_recurrence(ones(2)), ...
%!              @() ricemath.sequences.linear_recurrence_nth([1, 1], 0, 12), ...
%!              @() ricemath.sequences.linear_recurrence_nth_mod([1, 1], 0, 12, 101)};
%! for index = 1:numel(bad_calls)
%!     try
%!         bad_calls{index}();
%!         error('test:missing_error', 'Expected invalid length');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:sequences:invalid_input');
%!     end
%! end
%!test
%! % Given signed values, empty inputs and bad domains, preserve core behavior.
%! assert(ricemath.sequences.binomial_transform([-1, -2]), [-1; -3]);
%! assert(size(ricemath.sequences.berlekamp_massey([], 101)), [0, 1]);
%! guess = ricemath.sequences.guess_linear_recurrence([]);
%! assert(guess.found, 1);
%! assert(size(guess.out), [0, 1]);
%! bad = {@() ricemath.sequences.binomial_transform(ones(1, 129)), ...
%!        @() ricemath.sequences.binomial_transform([NaN, 1]), ...
%!        @() ricemath.sequences.binomial_transform([2^127]), ...
%!        @() ricemath.sequences.berlekamp_massey([1, 2], 4), ...
%!        @() ricemath.sequences.berlekamp_massey([-1, 2], 101), ...
%!        @() ricemath.sequences.linear_recurrence_nth([], [], 0)};
%! for index = 1:numel(bad)
%!     try
%!         bad{index}();
%!         error('test:missing_error', 'Expected invalid input');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:sequences:invalid_input');
%!     end
%! end
%!test
%! % Given absence, conversion boundaries and C errors, preserve the result contract.
%! guess = ricemath.sequences.guess_linear_recurrence([2, 3, 5, 7, 11, 13, 17, 19]);
%! assert(guess.found, 0);
%! assert(size(guess.out), [0, 1]);
%! assert(ricemath.sequences.binomial_transform(-2^127), -2^127);
%! for bad = {1i, sparse(1), NaN, Inf, 0.5, -2^128}
%!     try
%!         ricemath.sequences.binomial_transform(bad{1});
%!         error('test:missing_error', 'Expected invalid input');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:sequences:invalid_input');
%!     end
%! end
%! calls = {@() ricemath.sequences.fibonacci_into(95), ...
%!          @() ricemath.sequences.linear_recurrence_nth(2, 2^126, 1)};
%! for index = 1:numel(calls)
%!     try
%!         calls{index}();
%!         error('test:missing_error', 'Expected overflow');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:sequences:overflow');
%!     end
%! end
%! try
%!     ricemath_sequences_mex('linear_recurrence_nth', [1, 1]);
%!     error('test:missing_error', 'Expected argument count error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:sequences:invalid_input');
%! end
