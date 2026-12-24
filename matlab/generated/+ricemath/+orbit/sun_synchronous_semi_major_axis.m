function [result, err] = sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)
    % SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS C library sun_synchronous_semi_major_axis.
    % Usage: result = ricemath.orbit.sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)
    % Inputs: e, i, raan_dot, mu, j2, r_eq. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Measured: scalar structs with value and std_dev may replace numbers; the result
    % is a struct with value, std_dev and gradient (see docs/matlab.md).
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'sun_synchronous_semi_major_axis', e, i, raan_dot, mu, j2, r_eq);
end
