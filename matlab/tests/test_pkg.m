function test_pkg(mode)
    % TEST_PKG Build and install only in a temporary package environment.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        tests = strrep(fullfile(root, 'matlab', 'tests'), '''', '''''');
        code = ['addpath(''' tests '''); test_pkg(''isolated'');'];
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                   '''' strrep(code, '''', '''"''"''') ''' 2>&1'];
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    staging = fullfile(root, 'target', 'matlab-pkg-test');
    if ~exist(staging, 'dir')
        mkdir(staging);
    end
    folder = tempname(staging);
    mkdir(folder);
    cleanup = onCleanup(@() rmdir(folder, 's'));
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_orbit_mex');
    before = source_snapshot(fullfile(root, 'matlab'));
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    after = source_snapshot(fullfile(root, 'matlab'));
    assert(isequal(before, after), 'Package build changed the source tree');
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    metadata = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(metadata, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    package = fullfile(unpacked, ['ricemath-orbit-' version{1}]);
    assert(fileread(fullfile(package, 'DESCRIPTION')), metadata);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, license{1})), fileread(fullfile(root, license{1})));
    end
    index = fileread(fullfile(package, 'INDEX'));
    for name = ricemath_orbit_mex('functions')
        assert(~isempty(strfind(index, ['  ricemath.orbit.' name{1} sprintf('\n')])));
    end
    fail('build_pkg(fullfile(root, ''matlab'', ''forbidden-stage''), mex_file)', ...
         'outside source paths');
    assert(~exist(fullfile(root, 'matlab', 'forbidden-stage'), 'dir'));
    for path = {root, fullfile(root, 'target-sibling'), ...
                fullfile(root, 'target', '..', 'matlab', 'forbidden-stage')}
        fail('build_pkg(path{1}, mex_file)', 'outside source paths');
    end
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_orbit_mex;
    pkg('load', 'ricemath-orbit');
    assert(strncmp(which('ricemath_orbit_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.orbit.stumpff_c2'), folder, numel(folder)));
    assert(ricemath.orbit.stumpff_c2(0), 0.5);
    assert(isa(ricemath.orbit.stumpff_c2(single(0)), 'single'));
    pkg('unload', 'ricemath-orbit');
    pkg('uninstall', '-local', 'ricemath-orbit');
    assert(isempty(pkg('list', 'ricemath-orbit')));
    assert(isequal(before, source_snapshot(fullfile(root, 'matlab'))), ...
           'Package installation changed the source tree');
end

function entries = source_snapshot(folder)
    % Include file contents recursively, so same-size edits cannot escape detection.
    entries = {};
    children = dir(folder);
    for child = children(:).'
        if strcmp(child.name, '.') || strcmp(child.name, '..')
            continue
        end
        path = fullfile(folder, child.name);
        if child.isdir
            entries = [entries, source_snapshot(path)];
        else
            entries{end + 1} = {path, hash('sha256', fileread(path))};
        end
    end
end

%!test
%! % Given a built MEX, when packaged, then an isolated install loads and runs it.
%! test_pkg();
