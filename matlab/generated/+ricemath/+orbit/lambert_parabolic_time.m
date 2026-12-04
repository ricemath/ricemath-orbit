function [result, err] = lambert_parabolic_time(r1, r2, mu, direction)
    % LAMBERT_PARABOLIC_TIME C library lambert_parabolic_time.
    % Usage: result = ricemath.orbit.lambert_parabolic_time(r1, r2, mu, direction)
    % Inputs: r1, r2, mu, direction. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'lambert_parabolic_time', r1, r2, mu, direction);
end
