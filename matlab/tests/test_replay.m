function test_replay(text)
    % TEST_REPLAY Compare every native record through its public wrapper by bits.
    % Usage: test_replay(); reads RICEMATH_SEQUENCES_RESULTS, throws on differences.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        path = getenv('RICEMATH_SEQUENCES_RESULTS');
        assert(~isempty(path), 'RICEMATH_SEQUENCES_RESULTS must name native fixture results');
        text = fileread(path);
    end
    lines = strsplit(strtrim(text), '\n');
    count = 0;
    errors = 0;
    differences = 0;
    ending = [];
    seen = {};
    names = ricemath_sequences_mex('functions');
    names(strcmp(names, 'version')) = [];
    for line = 1:numel(lines)
        if strncmp(lines{line}, 'END ', 4)
            assert(isempty(ending), 'Duplicate END');
            ending = str2double(lines{line}(5:end));
            continue
        end
        assert(isempty(ending), 'Record after END');
        fields = strsplit(lines{line}, '\t');
        assert(numel(fields), 9);
        assert(fields{1}, 'R');
        assert(fields{2}, 'f64');
        count = count + 1;
        assert(str2double(fields{5}), count);
        name = fields{4};
        assert(names{str2double(fields{3}) + 1}, name);
        seen{end + 1} = name;
        expected = words(fields{7});
        status = str2double(fields{8});
        try
            [result, fault] = feval(['ricemath.sequences.' name], ...
                                    struct('slots', words(fields{6})));
            actual_status = 0;
            field = '-';
            if ~isempty(fault)
                actual_status = fault.status;
                if ~isempty(fault.field)
                    field = fault.field;
                end
                assert(isempty(result));
                assert(fault.code, actual_status);
                assert(fault.set, 0);
            end
            assert(actual_status, status);
            assert(field, fields{9});
            assert(isequal(result(:), expected(:)), 'Result bits differ');
        catch fault
            differences = differences + 1;
            if differences <= 10
                fprintf(2, 'Replay line %d, %s: %s\n', line, name, fault.message);
            end
        end
        errors = errors + (status ~= 0);
    end
    fprintf('MATLAB replay: %d rows, %d errors, %d functions, %d differences\n', ...
            count, errors, numel(unique(seen)), differences);
    assert(~isempty(ending) && ending == count && count > 0, 'END count mismatch');
    % The named numbers have no row in the shared fixture file; the C tests replay their own file.
    names = setdiff(names, {'motzkin', 'motzkin_u128', 'schroeder_large', ...
                            'schroeder_large_u128', 'schroeder_small', ...
                            'schroeder_small_u128', 'zigzag_work_len', ...
                            'prime_count_work_len', 'zigzag', 'zigzag_u128', ...
                            'bernoulli', 'genocchi', 'is_prime_u128', 'radical', ...
                            'abc_quality'});
    assert(sort(unique(seen)), sort(names));
    assert(differences, 0);
end

function result = words(text)
    % WORDS Decode raw uint64 words, treating '-' as an empty result.
    if strcmp(text, '-')
        result = zeros(0, 1, 'uint64');
        return
    end
    tokens = char(strsplit(text, ','));
    assert(size(tokens, 2), 16);
    assert(all(ismember(tokens(:), '0123456789abcdef')));
    result = bitor(bitshift(uint64(hex2dec(tokens(:, 1:8))), 32), ...
                   uint64(hex2dec(tokens(:, 9:16))));
end

%!test
%! % Given native results, when wrappers replay every R line, bits and details match.
%! test_replay();
%!test
%! % Given an unset variable, replay fails with a message naming it.
%! original = getenv('RICEMATH_SEQUENCES_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_SEQUENCES_RESULTS', original));
%! setenv('RICEMATH_SEQUENCES_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_SEQUENCES_RESULTS');
%!test
%! % Given an absent result marker, decode none; validate NaN payload words by bits.
%! raw = bitor(bitshift(uint64(hex2dec('fff80000')), 32), uint64(1));
%! [out, fault] = ricemath.sequences.is_prime(struct('slots', raw));
%! assert(isempty(fault));
%! assert(out, typecast(double(0), 'uint64'));
%! [out, fault] = ricemath.sequences.prev_prime(struct('slots', uint64(2)));
%! assert(isempty(out));
%! assert(fault.kind_name, 'no_value');
