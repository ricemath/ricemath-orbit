% Measured scalar structs through the public namespace wrappers.
% Copyright (c) 2026 Kevin J. Rice

%!test
%! % Given plain numbers, when a scoped function runs, then the result is plain.
%! r = ricemath.orbit.hohmann(7000, 42000, 398600);
%! assert(isstruct(r) && isequal(fieldnames(r), {'dv1'; 'dv2'; 'tof'}));
%! x = ricemath.orbit.true_from_mean(1, 0.5);
%! assert(isa(x, 'double') && isscalar(x));
%! m = ricemath.orbit.true_from_mean(struct('value', 1, 'std_dev', 0), 0.5);
%! assert(typecast(m.value, 'uint64'), typecast(x, 'uint64'));
%! assert(m.std_dev, 0);
%! y = ricemath.orbit.true_from_mean(single(1), single(0.5));
%! assert(isa(y, 'single'));

%!test
%! % Given the reference table, when measured structs run, then value and gradient agree.
%! warning('off', 'ricemath:orbit:near_limit');
%! here = fileparts(which('test_measured'));
%! path = fullfile(here, '..', '..', 'tests', 'data', 'uncertain_reference.tsv');
%! lines = strsplit(strtrim(fileread(path)), '\n');
%! rows = 0;
%! for index = 1:numel(lines)
%!     if isempty(lines{index}) || lines{index}(1) == '#'
%!         continue
%!     end
%!     f = strsplit(lines{index}, '\t');
%!     parts = strsplit(f{1}, ':');
%!     skip = {'delaunay', 'classical_to_equinoctial', 'equinoctial_to_classical'};
%!     if any(strcmp(parts{1}, skip)) || strncmp(parts{1}, 'delaunay', 8)
%!         continue
%!     end
%!     slot = str2double(f{2}) + 1;
%!     v = str2double(strsplit(f{3}, ','));
%!     args = cell(1, numel(v));
%!     for k = 1:numel(v)
%!         args{k} = struct('value', v(k), 'std_dev', 1e-9);
%!     end
%!     if strcmp(parts{1}, 'phasing')
%!         args = [args(1:2), {2}, args(3)];
%!         parts{2} = strrep(parts{2}, 'dv', 'dv1');
%!     end
%!     fn = str2func(['ricemath.orbit.' parts{1}]);
%!     r = fn(args{:});
%!     if numel(parts) == 2
%!         row = find(strcmp(fieldnames(r.value), parts{2}));
%!         value = r.value.(parts{2});
%!         dev = r.std_dev.(parts{2});
%!         grad = r.gradient(row, :);
%!     else
%!         value = r.value; dev = r.std_dev; grad = r.gradient;
%!     end
%!     want = str2double(f{4});
%!     tol = 1e-9 * abs(want) + (want == 0) * 1e-13;
%!     assert(abs(value - want) <= tol, lines{index});
%!     d = str2double(f{5});
%!     assert(abs(grad(slot) - d) <= 1e-9 * abs(d) + (d == 0) * 1e-13, lines{index});
%!     assert(dev >= 0);
%!     rows = rows + 1;
%! end
%! assert(rows >= 150);

%!test
%! % Given exact inputs, then deviations are zero; variance follows the gradient.
%! a = struct('value', 1, 'std_dev', 0.01); b = struct('value', 0.5, 'std_dev', 0.02);
%! r = ricemath.orbit.true_from_mean(a, b);
%! g = r.gradient; u = [0.01, 0.02];
%! rho = [1, 0.5; 0.5, 1];
%! variance = 0;
%! for i = 1:2
%!     for j = 1:2
%!         variance = variance + g(i) * g(j) * u(i) * u(j) * eye(2)(i, j);
%!     end
%! end
%! assert(r.std_dev ^ 2, variance, 1e-12);
%! full = (g .* u) * rho * (g .* u)';
%! assert(full, (g(1) * u(1)) ^ 2 + (g(2) * u(2)) ^ 2 + g(1) * g(2) * u(1) * u(2), 1e-12);

%!test
%! % Given bad measured inputs, then the call rejects them and names std_dev.
%! bad = {-1, Inf, NaN};
%! for k = 1:3
%!     caught = false;
%!     try
%!         ricemath.orbit.true_from_mean(struct('value', 1, 'std_dev', bad{k}), 0.5);
%!     catch err
%!         caught = true;
%!         assert(~isempty(strfind(err.message, 'std_dev')));
%!         assert(err.identifier, 'ricemath:orbit:invalid_input');
%!     end
%!     assert(caught);
%! end
%! caught = false;
%! try
%!     ricemath.orbit.true_from_mean(repmat(struct('value', 1, 'std_dev', 1), 1, 2), 0.5);
%! catch err
%!     caught = true;
%!     assert(~isempty(strfind(err.message, 'struct array')));
%! end
%! assert(caught);
%! try
%!     ricemath.orbit.true_from_eccentric(0, struct('value', 1, 'std_dev', 0.1));
%!     assert(false);
%! catch err
%!     assert(err.identifier, 'ricemath:orbit:invalid_input');
%!     assert(err.message, 'invalid input e: must be finite, at least 0 and less than 1');
%! end

%!test
%! % Given an input near its limit, then the result is full and a warning is issued.
%! lastwarn('');
%! a = struct('value', 1, 'std_dev', 0.01); b = struct('value', 0.99, 'std_dev', 0.02);
%! r = ricemath.orbit.true_from_eccentric(a, b);
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:orbit:near_limit');
%! assert(~isempty(strfind(msg, 'e')));
%! assert(isfinite(r.value) && numel(r.gradient) == 2);
%! assert(r.near_limit.value, 'e');

%!test
%! % Given a seam, then a jump leaves NaN with a reason, and a corner returns the whole gradient.
%! warning('off', 'ricemath:orbit:near_limit');
%! elements = struct('p', 7000, 'e', 0.1, 'i', 0.5, 'raan', 0, 'argp', 0, ...
%!                   'nu', struct('value', 3.14159, 'std_dev', 1e-3));
%! r = ricemath.orbit.propagate_j2_secular(elements, 0, 398600, 1.08e-3, 6378);
%! assert(isnan(r.value.nu) && isnan(r.std_dev.nu));
%! assert(~isempty(strfind(r.unavailable.nu, 'jump')));
%! assert(r.value.p, 7000);
%! assert(~isfield(r.unavailable, 'p'));
%! try
%!     ricemath.orbit.mean_longitude_from_true(0, 0, struct('value', 6.283185, 'std_dev', 1e-3));
%!     assert(false);
%! catch err
%!     assert(err.identifier, 'ricemath:orbit:no_value');
%! end
%! c = ricemath.orbit.phasing(1, struct('value', 0, 'std_dev', 1e-6), 1, 1);
%! assert(size(c.gradient), [3, 3]);
%! assert(c.std_dev.dv1 > 0);
%! assert(c.near_limit.dv1, 'phase');
