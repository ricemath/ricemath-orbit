% Two-line element functions against tests/data/tle.tsv (read in place), run from the repository root.
% Copyright (c) 2026 Kevin J. Rice

%!function rows = tle_rows()
%!    text = fileread(fullfile('tests', 'data', 'tle.tsv'));
%!    lines = strsplit(text, "\n");
%!    rows = {};
%!    for k = 1:numel(lines)
%!        if ~isempty(lines{k}) && lines{k}(1) ~= '#'
%!            rows{end + 1} = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!        end
%!    end
%!end

%!test
%! % Given the generated checksum rows, when summed, then the digit equals the reference.
%! rows = tle_rows();
%! count = 0;
%! for k = 1:numel(rows)
%!     f = rows{k};
%!     if strcmp(f{1}, 'tle_checksum')
%!         assert(ricemath.orbit.tle_checksum(f{3}), str2double(f{4}));
%!         count = count + 1;
%!     end
%! end
%! assert(count, 40);

%!test
%! % Given the generated line pairs, when parsed, then fields match at 2.3e-16 relative or the error names the field.
%! rows = tle_rows();
%! ok = 0;
%! bad = 0;
%! names = {'epoch_day', 'ndot', 'nddot', 'bstar', 'eccentricity', 'inclination', ...
%!          'raan', 'arg_perigee', 'mean_anomaly', 'mean_motion'};
%! for k = 1:numel(rows)
%!     f = rows{k};
%!     if ~strcmp(f{1}, 'parse_tle')
%!         continue
%!     end
%!     [t, err] = ricemath.orbit.parse_tle(f{3}, f{4});
%!     if ~strcmp(f{2}, '-')
%!         assert(isempty(t));
%!         assert(err.kind_name, 'invalid_input');
%!         assert(err.field, f{2});
%!         bad = bad + 1;
%!         continue
%!     end
%!     assert(isempty(err));
%!     want = cellfun(@str2double, f(5:18));
%!     assert(t.satnum, want(1));
%!     assert(t.epoch_year, want(2));
%!     for i = 1:numel(names)
%!         assert(abs(t.(names{i}) - want(2 + i)) <= 2.3e-16 * abs(want(2 + i)));
%!     end
%!     assert(t.rev_number, want(13));
%!     assert(t.element_number, want(14));
%!     ok = ok + 1;
%! end
%! assert([ok, bad], [80, 26]);

%!test
%! % Given a bad line, when parsed with one output, then the Octave error id is the C kind name.
%! caught = false;
%! try
%!     ricemath.orbit.parse_tle('1 short', '2 short');
%! catch err
%!     caught = true;
%!     assert(err.identifier, 'ricemath:orbit:invalid_input');
%! end
%! assert(caught);

%!test
%! % Given a parsed element set, when sgp4_init runs, then the model has 64 words; a bad gravity code fails.
%! rows = tle_rows();
%! for k = 1:numel(rows)
%!     if strcmp(rows{k}{1}, 'parse_tle') && strcmp(rows{k}{2}, '-')
%!         t = ricemath.orbit.parse_tle(rows{k}{3}, rows{k}{4});
%!         [model, err] = ricemath.orbit.sgp4_init(t, 0);
%!         if isempty(err)
%!             assert(size(model.words), [1, 64]);
%!             assert(class(model.words), 'uint64');
%!             [model, err] = ricemath.orbit.sgp4_init(t, 7);
%!             assert(isempty(model));
%!             assert(err.kind_name, 'invalid_input');
%!             break
%!         end
%!     end
%! end
%! assert(isempty(err));
