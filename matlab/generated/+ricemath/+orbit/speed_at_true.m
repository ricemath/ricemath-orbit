function [result, err] = speed_at_true(p, e, nu, mu)
    % SPEED_AT_TRUE C library speed_at_true.
    % Usage: result = ricemath.orbit.speed_at_true(p, e, nu, mu)
    % Inputs: p, e, nu, mu. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Measured: scalar structs with value and std_dev may replace numbers; the result
    % is a struct with value, std_dev and gradient (see docs/matlab.md).
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'speed_at_true', p, e, nu, mu);
end
