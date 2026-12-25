function test_named_numbers()
    % TEST_NAMED_NUMBERS Replay zigzag_u128, bernoulli and genocchi against the shared
    % reference rows.
    % Usage: test('test_named_numbers'); no inputs or outputs.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the reference rows of zigzag, bernoulli and genocchi,
%! % the MATLAB functions give the same values.
%! text = fileread('tests/generated/named_numbers.tsv');
%! lines = strsplit(strtrim(text), "\n");
%! checked = struct('zigzag', 0, 'bernoulli', 0, 'genocchi', 0);
%! for k = 1:numel(lines)
%!     fields = strsplit(lines{k}, "\t");
%!     if numel(fields) ~= 3 || strcmp(fields{1}, 'function') || fields{1}(1) == '#'
%!         continue
%!     end
%!     name = fields{1};
%!     n = str2double(fields{2});
%!     if strcmp(name, 'zigzag')
%!         [got, fault] = ricemath.sequences.zigzag_u128(n);
%!         expected = str2double(fields{3});
%!     elseif strcmp(name, 'genocchi')
%!         [got, fault] = ricemath.sequences.genocchi(n);
%!         expected = str2double(fields{3});
%!     elseif strcmp(name, 'bernoulli')
%!         [got, fault] = ricemath.sequences.bernoulli(n);
%!         parts = strsplit(fields{3}, '/');
%!         expected = [str2double(parts{1}); str2double(parts{2})];
%!     else
%!         continue
%!     end
%!     if ~isempty(fault)
%!         % Values beyond the C range return an overflow error, as the Rust test expects.
%!         assert(fault.kind_name, 'overflow');
%!         assert(isempty(got));
%!         continue
%!     end
%!     % The double result is exact up to flintmax; beyond it both sides round to
%!     % the nearest double.
%!     assert(got(:), expected(:));
%!     checked.(name) = checked.(name) + 1;
%! end
%! assert(checked.zigzag >= 30);
%! assert(checked.bernoulli >= 30);
%! assert(checked.genocchi >= 30);

%!test
%! % Given n = 16, bernoulli returns the reduced fraction -3617/510 as numerator and denominator.
%! [got, fault] = ricemath.sequences.bernoulli(16);
%! assert(isempty(fault));
%! assert(got(:), [-3617; 510]);

%!test
%! % Given n = 8, genocchi returns 17, the same value as the C library.
%! [got, fault] = ricemath.sequences.genocchi(8);
%! assert(isempty(fault));
%! assert(got, 17);

%!test
%! % Given n = 10 for zigzag_u128, the result is the Euler number 50521.
%! [got, fault] = ricemath.sequences.zigzag_u128(10);
%! assert(isempty(fault));
%! assert(got, 50521);

%!test
%! % Given a negative index, each new function rejects it before the C call.
%! % The gateway throws an error whose message contains "outside C range".
%! names = {'zigzag_u128', 'bernoulli', 'genocchi'};
%! for index = 1:numel(names)
%!     try
%!         feval(['ricemath.sequences.' names{index}], -1);
%!         error('test:no_error', 'expected an error');
%!     catch err
%!         assert(~isempty(strfind(err.message, 'C range')));
%!     end
%! end

%!test
%! % Given n = 64, bernoulli returns the overflow error and an empty result.
%! [got, fault] = ricemath.sequences.bernoulli(64);
%! assert(isempty(got));
%! assert(fault.kind_name, 'overflow');
