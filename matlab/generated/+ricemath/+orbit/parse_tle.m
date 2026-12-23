function [result, err] = parse_tle(line1, line2)
    % PARSE_TLE C library parse_tle.
    % Usage: result = ricemath.orbit.parse_tle(line1, line2)
    % Inputs: the two TLE lines, char rows. Output: scalar struct of the C field names; angles degrees.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'parse_tle', line1, line2);
end
