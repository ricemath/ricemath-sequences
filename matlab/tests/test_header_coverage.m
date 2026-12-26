function test_header_coverage(header, folder)
    % TEST_HEADER_COVERAGE Check that every C sequence function has a MATLAB function.
    % Usage: test_header_coverage(); reads the C header and the generated folder.
    % Each exception names its reason; a missing function fails and is named.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        header = fileread('capi/include/ricemath_sequences.h');
        folder = 'matlab/generated/+ricemath/+sequences';
    end
    % Exceptions: name -> reason (documented in docs/matlab.md).
    helper = 'fixed C error helper; MATLAB reports kind names in each error';
    exceptions = struct('error_kind', helper, 'error_kind_name', helper, ...
                        'prime_count', 'caller work buffer: the gateway has no form for it', ...
                        'factor', 'caller buffers for primes and exponents: no gateway form', ...
                        'factor_u128', 'caller buffers for primes and exponents: no gateway form');
    pattern = ['(?m)^\s*(?:int32_t|void|uint32_t|size_t|const char \*)\s*\*?' ...
               '\s*rm_sequences_(\w+)\s*\('];
    tokens = regexp(header, pattern, 'tokens');
    names = unique(cellfun(@(t) t{1}, tokens, 'UniformOutput', false));
    assert(numel(names) > 0, 'No C functions found in the header');
    missing = {};
    for index = 1:numel(names)
        name = names{index};
        if isfield(exceptions, name)
            continue
        end
        if ~exist(fullfile(folder, [name '.m']), 'file')
            missing{end + 1} = name; %#ok<AGROW>
        end
    end
    if ~isempty(missing)
        error('ricemath:test:missing', 'MATLAB lacks C functions: %s', strjoin(missing, ', '));
    end
end

%!test
%! % Given the real header and folder, the coverage check passes.
%! test_header_coverage();

%!test
%! % Given an empty folder (a copy without the new functions), the check fails and names a function.
%! header = fileread('capi/include/ricemath_sequences.h');
%! empty_folder = tempname();
%! try
%!     test_header_coverage(header, empty_folder);
%!     error('expected failure');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:test:missing'));
%!     assert(~isempty(strfind(err.message, 'bernoulli')));
%! end
