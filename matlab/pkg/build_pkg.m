function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a prebuilt Octave package outside the checkout and archive it.
    % Usage: archive = build_pkg(out_dir, mex_file); both inputs are paths.
    % Output: absolute tar.gz path; out_dir's parent must exist, outside the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    mex_file = canonicalize_file_name(mex_file);
    assert(~isempty(mex_file) && exist(mex_file, 'file') == 3, 'Expected a built MEX file');
    out_dir = output_folder(out_dir, root);
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    crate = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                   'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate{1}), 'Package and crate versions differ');
    name = ['ricemath-sequences-' version{1}];
    staging = tempname(out_dir);
    mkdir(staging);
    remove_staging = onCleanup(@() rmdir(staging, 's'));
    package = fullfile(staging, name);
    mkdir(package);
    copyfile(fullfile(root, 'matlab/src'), fullfile(package, 'inst'));
    copyfile(fullfile(root, 'matlab/generated/+ricemath'), fullfile(package, 'inst/+ricemath'));
    copyfile(mex_file, fullfile(package, 'inst', ['ricemath_sequences_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab/pkg/DESCRIPTION'), fullfile(package, 'DESCRIPTION'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'LICENSE-MIT'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(package, 'LICENSE-APACHE'));
    write_text(fullfile(package, 'COPYING'), ...
               ['MIT OR Apache-2.0; choose either license.' newline ...
                fileread(fullfile(root, 'LICENSE-MIT')) newline ...
                fileread(fullfile(root, 'LICENSE-APACHE'))]);
    original = pwd();
    restore = onCleanup(@() cd(original));
    cd(root);
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'Could not list generated functions: %s', listed);
    names = strsplit(strtrim(listed), newline);
    entries = cellfun(@(name) ['  ricemath.sequences.' name newline], ...
                      names, 'UniformOutput', false);
    write_text(fullfile(package, 'INDEX'), ...
               ['ricemath-sequences >> RiceMath sequences' newline ...
                'Integer sequences and recurrences' newline entries{:}]);
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end

function folder = output_folder(folder, root)
    % OUTPUT_FOLDER Resolve existing parents and reject paths within the checkout.
    folder = make_absolute_filename(folder);
    if exist(folder, 'dir')
        folder = canonicalize_file_name(folder);
    else
        [parent, leaf, extension] = fileparts(folder);
        parent = canonicalize_file_name(parent);
        assert(~isempty(parent), 'Output parent must exist');
        folder = fullfile(parent, [leaf extension]);
    end
    root = canonicalize_file_name(root);
    assert(~strcmp(folder, root) && ~strncmp(folder, [root filesep], numel(root) + 1), ...
           'Package output must be outside the checkout');
    if ~exist(folder, 'dir')
        [success, message] = mkdir(folder);
        assert(success, message);
    end
end

function write_text(path, text)
    % WRITE_TEXT Close each staged text file even when a write fails.
    file = fopen(path, 'w');
    assert(file >= 0, 'Cannot open %s', path);
    close_file = onCleanup(@() fclose(file));
    count = fprintf(file, '%s', text);
    assert(count == numel(text), 'Incomplete write to %s', path);
end
