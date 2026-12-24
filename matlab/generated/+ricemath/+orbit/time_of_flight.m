function [result, err] = time_of_flight(p, e, nu1, nu2, mu)
    % TIME_OF_FLIGHT C library time_of_flight.
    % Usage: result = ricemath.orbit.time_of_flight(p, e, nu1, nu2, mu)
    % Inputs: p, e, nu1, nu2, mu. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Measured: scalar structs with value and std_dev may replace numbers; the result
    % is a struct with value, std_dev and gradient (see docs/matlab.md).
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'time_of_flight', p, e, nu1, nu2, mu);
end
