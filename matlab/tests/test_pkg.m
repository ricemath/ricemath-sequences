function test_pkg(folder, mex_file)
    % TEST_PKG Build and install the binary package in isolated temporary storage.
    % Usage: test_pkg(); no inputs or outputs; asserts installed calls work.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        remove_folder = onCleanup(@() rmdir(folder, 's'));
        mex_file = which('ricemath_sequences_mex');
        command = sprintf(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                           '"addpath(fullfile(pwd(), ''matlab/tests'')); ' ...
                           'test_pkg(''%s'', ''%s'')"'], ...
                          folder, mex_file);
        [status, output] = system(command);
        assert(status == 0, 'Package subprocess failed: %s', output);
        return
    end
    addpath(fullfile(pwd(), 'matlab/pkg'));
    addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
            fileparts(mex_file));
    fail('build_pkg(pwd(), mex_file)', 'outside the checkout');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    assert(numel(dir(fullfile(folder, 'build'))), 3, 'Only the tarball should remain');
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'local_packages'));
    pkg('global_list', fullfile(folder, 'global_packages'));
    uninstall = onCleanup(@() uninstall_package());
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
    crate = regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once');
    assert(ricemath.sequences.version(), crate{1});
    pkg('unload', 'ricemath-sequences');
    clear ricemath_sequences_mex;
    pkg('uninstall', '-local', 'ricemath-sequences');
    assert(isempty(pkg('list')));
end

function uninstall_package()
    % UNINSTALL_PACKAGE Remove an installed test package even after a failed assertion.
    packages = pkg('list', 'ricemath-sequences');
    if ~isempty(packages)
        pkg('unload', 'ricemath-sequences');
        clear ricemath_sequences_mex;
        pkg('uninstall', '-local', 'ricemath-sequences');
    end
end

%!test
%! % Given an isolated prefix, when installed and loaded, the packaged call works.
%! test_pkg();
