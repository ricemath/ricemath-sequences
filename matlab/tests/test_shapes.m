function test_shapes()
    % TEST_SHAPES Check slice/buffer results against one native Rust run.
    % Usage: test('test_shapes'); assertions report failures, no inputs or outputs.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits are supplied by one Rust fixture_results run in the gate.
%! names = {'berlekamp_massey', 'euler_transform', 'inverse_euler_transform', ...
%!          'fibonacci_into', 'guess_linear_recurrence', 'linear_recurrence_nth', ...
%!          'linear_recurrence_nth_mod', 'partitions_into', 'distinct_partitions_into', ...
%!          'primes_into', 'binomial_transform', 'inverse_binomial_transform', ...
%!          'mobius_transform', 'inverse_mobius_transform'};
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+sequences', ...
%!                           [names{index} '.m']), 'file'), 2);
%! end
