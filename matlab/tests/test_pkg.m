function test_pkg()
    % TEST_PKG Build and install the binary package in isolated temporary storage.
    % Usage: test_pkg(); no inputs or outputs; asserts installed calls work.
    % Copyright (c) 2026 Kevin J. Rice
    original_path = path();
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    folder = tempname();
    mkdir(folder);
    restore = onCleanup(@() cleanup(folder, original_path, prefix, archprefix, ...
                                    local_list, global_list));
    addpath(fullfile(pwd(), 'matlab/pkg'));
    mex_file = which('ricemath_sequences_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'local_packages'));
    pkg('global_list', fullfile(folder, 'global_packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
            fileparts(mex_file));
    clear ricemath_sequences_mex;
    pkg('load', 'ricemath-sequences');
    installed = which('ricemath_sequences_mex');
    assert(strncmp(installed, folder, numel(folder)), 'MEX must load from temporary prefix');
    assert(strncmp(which('ricemath.sequences.fibonacci'), folder, numel(folder)), ...
           'Wrapper must load from temporary prefix');
    assert(ricemath.sequences.fibonacci(10), 55);
    assert(ricemath.sequences.version(), '0.1.0');
    pkg('unload', 'ricemath-sequences');
    clear ricemath_sequences_mex;
    pkg('uninstall', '-local', 'ricemath-sequences');
    assert(isempty(pkg('list')));
end

function cleanup(folder, original_path, prefix, archprefix, local_list, global_list)
    % CLEANUP Restore interpreter state and remove only this test's temporary folder.
    clear ricemath_sequences_mex;
    path(original_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    pkg('global_list', global_list);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! % Given an isolated prefix, when installed and loaded, the packaged call works.
%! test_pkg();
