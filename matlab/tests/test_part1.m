function test_part1()
    % TEST_PART1 Check the gateway contract against one native Rust replay.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits and inputs come from one Rust fixture_results run by the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_ORBIT_RESULTS')), '\n');
%! names = {'true_from_eccentric', 'stumpff_c2', 'plane_change'};
%! ids = [0, 11, 23];
%! for index = 1:numel(names)
%!     for precision = {'f64', 'f32'}
%!         matched = false;
%!         for row = rows
%!             cells = strsplit(row{1}, '\t');
%!             if numel(cells) ~= 8 || ~strcmp(cells{2}, precision{1}) ...
%!                     || str2double(cells{3}) ~= ids(index) || ~strcmp(cells{7}, '0') ...
%!                     || strcmp(cells{6}, '0000000000000000')
%!                 continue;
%!             end
%!             words = strsplit(cells{5}, ',');
%!             args = cellfun(@hex2num, words, 'UniformOutput', false);
%!             if strcmp(precision{1}, 'f32')
%!                 args = cellfun(@single, args, 'UniformOutput', false);
%!             end
%!             actual = feval(['ricemath.orbit.', names{index}], args{:});
%!             assert(typecast(double(actual), 'uint64'), typecast(hex2num(cells{6}), 'uint64'));
%!             matched = true;
%!             break;
%!         end
%!         assert(matched);
%!     end
%! end

%!test
%! result = ricemath.orbit.mean_from_eccentric([0; 1], [0, 0.5, 0.9]);
%! assert(size(result), [2, 3]);
%! assert(result(:, 1), [0; 1]);
%! assert(isa(ricemath.orbit.stumpff_c2(single(0)), 'single'));
%! fail('ricemath.orbit.stumpff_c2(1i)', 'real');
%! try
%!     ricemath.orbit.true_from_eccentric(0, -1);
%!     error('test:missing_error', 'Expected an error');
%! catch err
%!     assert(err.identifier, 'ricemath:orbit:invalid_input');
%! end

%!test
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.orbit.version(), version{1});
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), '\n');
%! assert(sort(ricemath_orbit_mex('functions')), sort(names));
%! for name = names
%!     assert(exist(fullfile('matlab/generated/+ricemath/+orbit', [name{1}, '.m']), 'file'), 2);
%! end

%!test
%! a = [1; 0; 0];
%! result = ricemath.orbit.add(a, single([0; 1; 0]));
%! assert(result.v(:), single([1; 1; 0]));
%! assert(isa(result.v, 'single'));
%! assert(size(ricemath.orbit.stumpff_c2(zeros(0, 2))), [0, 2]);
%! assert(ricemath.orbit.stumpff_c2(zeros(2, 1, 3)), ones(2, 1, 3) / 2);
%! fail('ricemath.orbit.stumpff_c2(ones(2), 0)', 'too many inputs');
%! fail('ricemath_orbit_mex(''unknown'')', 'unknown function');
%! fail('ricemath_orbit_mex(''stumpff_c2'')', 'wrong argument count');
%! fail('ricemath.orbit.mean_from_eccentric(ones(2), ones(3))', 'incompatible shapes');
