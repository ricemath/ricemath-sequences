function failures = run_tests()
    % RUN_TESTS Run every MATLAB/Octave test function and return the failure count.
    % Usage: failures = run_tests(); no inputs; output is a count of failed tests.
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'quiet');
        failures = failures + total - passed;
        if total == 0
            failures = failures + 1;
        end
    end
end
