function test_pkg(mode)
    % TEST_PKG Build and install only in a temporary package environment.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        code = ['addpath(''' fullfile(root, 'matlab', 'tests') '''); test_pkg(''isolated'');'];
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                   '''' strrep(code, '''', '''"''"''') ''''];
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() rmdir(folder, 's'));
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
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

%!test
%! % Given a built MEX, when packaged, then an isolated install loads and runs it.
%! test_pkg();
