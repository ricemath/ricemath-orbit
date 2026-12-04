function test_pkg()
    % TEST_PKG Build and install only in a temporary package environment.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    [prefix, arch] = pkg('prefix');
    local_list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_environment(saved_path, prefix, arch, local_list, folder));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_orbit_mex');
    before = dir(fullfile(root, 'matlab', '**', '*'));
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    after = dir(fullfile(root, 'matlab', '**', '*'));
    assert(isequal(before, after), 'Package build changed the source tree');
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
end

function restore_environment(saved_path, prefix, arch, local_list, folder)
    path(saved_path);
    clear ricemath_orbit_mex;
    pkg('prefix', prefix, arch);
    pkg('local_list', local_list);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! % Given a built MEX, when packaged, then an isolated install loads and runs it.
%! test_pkg();
