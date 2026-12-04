% Error forms through the public namespace wrappers.
% Copyright (c) 2026 Kevin J. Rice

%!test
%! % Given invalid eccentricity, the two-output form returns C error details.
%! [result, err] = ricemath.orbit.true_from_eccentric(0, 1);
%! assert(isempty(result));
%! assert(err.status, 513);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'e');
%! assert(err.reason, 'must be finite, at least 0 and less than 1');
%! assert(err.message, ['invalid input e: ' err.reason]);

%!test
%! % Given success, the two-output form returns an empty error.
%! [result, err] = ricemath.orbit.true_from_eccentric(0, 0);
%! assert(result, 0);
%! assert(isempty(err));

%!test
%! % Given invalid eccentricity, one output throws the Rust Display message.
%! caught = false;
%! try
%!     result = ricemath.orbit.true_from_eccentric(0, 1);
%! catch err
%!     caught = true;
%!     assert(err.identifier, 'ricemath:orbit:invalid_input');
%!     assert(err.message, ...
%!            'invalid input e: must be finite, at least 0 and less than 1');
%! end
%! assert(caught);

%!test
%! % Given each fixture error kind, both output forms preserve the C details.
%! test_replay('errors');

%!test
%! % Given a later broadcast error, no partial result escapes either output form.
%! [result, err] = ricemath.orbit.true_from_eccentric([0, 0], [0, 1]);
%! assert(isempty(result));
%! assert(err.status, 513);
%! assert(err.code, err.status);
%! assert(err.set, 0);
%! assert(~isfield(err, 'expected'));
%! assert(~isfield(err, 'found_value'));
%! [result, err] = ricemath.orbit.version();
%! assert(ischar(result));
%! assert(isempty(err));
