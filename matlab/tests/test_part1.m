function test_part1()
    % TEST_PART1 Check scalar bindings, shapes, errors and generated coverage.
    % Usage: test('test_part1'); no inputs or outputs; assertions report errors.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected integer bits come from one native Rust fixture_results run in the gate.
%! lines = strsplit(fileread(getenv('RICEMATH_SEQUENCES_RESULTS')), '\n');
%! names = {'fibonacci', 'factorial', 'totient'};
%! for index = 1:numel(names)
%!     matched = false;
%!     for row = 1:numel(lines)
%!         fields = strsplit(lines{row}, '\t');
%!         if numel(fields) ~= 9 || ~strcmp(fields{4}, names{index})
%!             continue;
%!         end
%!         if ~strcmp(fields{8}, '0')
%!             continue;
%!         end
%!         bits = uint64(sscanf(fields{6}, '%16lx'));
%!         if strcmp(names{index}, 'totient')
%!             input = double(bits);
%!         else
%!             input = typecast(bits, 'double');
%!         end
%!         if input < 10 || input > 50
%!             continue;
%!         end
%!         expected = double(uint64(sscanf(fields{7}, '%16lx')));
%!         actual = feval(['ricemath.sequences.' names{index}], input);
%!         assert(typecast(actual, 'uint64'), typecast(expected, 'uint64'));
%!         matched = true;
%!         break;
%!     end
%!     assert(matched);
%! end

%!test
%! actual = ricemath.sequences.binomial([3; 4], [0, 1, 2]);
%! assert(size(actual), [2, 3]);
%! assert(actual, [1, 3, 3; 1, 4, 6]);
%! assert(size(ricemath.sequences.fibonacci(zeros(0, 3))), [0, 3]);
%! option = ricemath.sequences.polygonal_index(3, [3, 4]);
%! assert(option.found, [1, 0]);
%! assert(option.out, [2, 0]);

%!test
%! try
%!     ricemath.sequences.totient(0);
%!     error('test:missing_error', 'Expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:sequences:invalid_input');
%!     assert(~isempty(strfind(fault.message, 'n')));
%! end

%!test
%! version = regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.sequences.version(), version{1});
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listed), '\n');
%! assert(sort(ricemath_sequences_mex('functions')(:)), sort(names(:)));
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+sequences', ...
%!                           [names{index} '.m']), 'file'), 2);
%! end

%!test
%! bad = {-1, 0.5, NaN, Inf, 2^32, 1i, sparse(1)};
%! for index = 1:numel(bad)
%!     try
%!         ricemath.sequences.fibonacci(bad{index});
%!         error('test:missing_error', 'Expected invalid input');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:sequences:invalid_input');
%!     end
%! end
%! assert(size(ricemath.sequences.binomial(3, [0; 1])), [2, 1]);
%! membership = ricemath.sequences.fibonacci_index([0, 4]);
%! assert(membership.found, [1, 0]);

%!test
%! path = 'matlab/generated/+ricemath/+sequences/fibonacci.m';
%! original = fileread(path);
%! restore = onCleanup(@() system('python3 -I tools/matlab/gen_mex.py'));
%! file = fopen(path, 'w');
%! assert(file >= 0);
%! fprintf(file, '%s\n%% deliberate drift\n', original);
%! fclose(file);
%! [status, difference] = system('python3 -I tools/matlab/gen_mex.py --check');
%! assert(status, 1);
%! assert(~isempty(strfind(difference, '+%% deliberate drift')));
%! clear restore;
