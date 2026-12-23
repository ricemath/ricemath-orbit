function [result, err] = sgp4_init(tle, gravity)
    % SGP4_INIT C library sgp4_init.
    % Usage: result = ricemath.orbit.sgp4_init(tle, gravity)
    % Inputs: a parse_tle struct; gravity 0 (WGS-72) or 1 (WGS-84). Output: struct with uint64 words.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'sgp4_init', tle, gravity);
end
