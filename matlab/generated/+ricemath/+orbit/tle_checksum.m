function [result, err] = tle_checksum(line)
    % TLE_CHECKSUM C library tle_checksum.
    % Usage: result = ricemath.orbit.tle_checksum(line)
    % Input: one TLE line, a char row. Output: the checksum digit 0 to 9 (modulo 10 sum), a double.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'tle_checksum', line);
end
