function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside source paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    absolute = make_absolute_filename(out_dir);
    parts = strsplit(absolute, filesep);
    assert(~any(strcmp(parts, '..')), 'build_pkg: output must be outside source paths');
    ancestor = absolute;
    suffix = '';
    while ~exist(ancestor, 'dir')
        [parent, leaf] = fileparts(ancestor);
        suffix = fullfile(leaf, suffix);
        ancestor = parent;
    end
    resolved = fullfile(canonicalize_file_name(ancestor), suffix);
    assert_staging(resolved, root);
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    assert_staging(out_dir, root);
    assert(exist(mex_file, 'file') ~= 0, 'build_pkg: missing MEX file');
    description = fullfile(root, 'matlab', 'pkg', 'DESCRIPTION');
    metadata = fileread(description);
    version = regexp(metadata, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate_version{1}), 'Package version differs from Cargo.toml');
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-orbit-' version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_orbit_mex.' mexext()]));
    copyfile(description, fullfile(package, 'DESCRIPTION'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'LICENSE-MIT'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(package, 'LICENSE-APACHE'));
    command = ['python3 -I ' shell_quote(fullfile(root, 'tools', 'matlab', 'gen_mex.py')) ...
               ' --list'];
    [status, listing] = system(command);
    assert(status == 0, 'Cannot list the generated API');
    index = sprintf('ricemath-orbit >> Two-body orbital mechanics\nOrbit\n');
    for function_name = strsplit(strtrim(listing), '\n')
        index = [index sprintf('  ricemath.orbit.%s\n', function_name{1})];
    end
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'Cannot write package INDEX');
    close_file = onCleanup(@() fclose(file));
    fprintf(file, '%s', index);
    clear close_file;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function quoted = shell_quote(value)
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end

function assert_staging(path, root)
    % Only target descendants are writable staging locations inside the checkout.
    inside = strcmp(path, root) || strncmp(path, [root filesep], numel(root) + 1);
    target = fullfile(root, 'target');
    isolated = strncmp(path, [target filesep], numel(target) + 1);
    assert(~inside || isolated, 'build_pkg: output must be outside source paths');
end
