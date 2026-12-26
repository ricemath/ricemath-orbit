function [result, err] = constant_acceleration_time(dv, a)
    % CONSTANT_ACCELERATION_TIME C library constant_acceleration_time.
    % Usage: result = ricemath.orbit.constant_acceleration_time(dv, a)
    % Inputs: dv, a. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'constant_acceleration_time', dv, a);
end
