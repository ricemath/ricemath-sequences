function test_errors()
    % TEST_ERRORS Check throwing and returned C errors, including vector calls.
    % Usage: test('test_errors'); no inputs or outputs.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each fixture error kind, both output forms preserve the C detail.
%! calls = {@() ricemath.sequences.totient(0), ...
%!          @() ricemath.sequences.factorial(21), ...
%!          @() ricemath.sequences.prev_prime(2), ...
%!          @() ricemath.sequences.linear_recurrence_nth([1, 1], 0, 3)};
%! kinds = {'invalid_input', 'overflow', 'no_value', 'invalid_input'};
%! codes = [1, 2, 3, 1];
%! for index = 1:numel(calls)
%!     [result, fault] = calls{index}();
%!     assert(isempty(result));
%!     assert(fault.kind_name, kinds{index});
%!     assert(mod(fault.status, 256), codes(index));
%!     assert(fault.code, fault.status);
%!     assert(fault.set, 0);
%!     assert(isfield(fault, 'field') && isfield(fault, 'reason'));
%!     assert(~isfield(fault, 'expected'));
%!     try
%!         calls{index}();
%!         error('test:missing_error', 'Expected a C status error');
%!     catch thrown
%!         assert(thrown.identifier, ['ricemath:sequences:' kinds{index}]);
%!         assert(thrown.message, fault.message);
%!     end
%! end
%! assert(fault.field, 'init');
%! assert(fault.message, ['invalid input init: ' fault.reason]);
%!test
%! % Given successful scalar, broadcast, option and vector calls, err is empty.
%! calls = {@() ricemath.sequences.fibonacci([1, 2]), ...
%!          @() ricemath.sequences.polygonal_index(3, 4), ...
%!          @() ricemath.sequences.binomial_transform([1, 2]), ...
%!          @() ricemath.sequences.version()};
%! for index = 1:numel(calls)
%!     [result, fault] = calls{index}();
%!     assert(isempty(fault));
%!     assert(isequal(result, calls{index}()));
%! end
%! [result, fault] = ricemath.sequences.totient([1, 0, 2]);
%! assert(isempty(result));
%! assert(fault.field, 'n');
