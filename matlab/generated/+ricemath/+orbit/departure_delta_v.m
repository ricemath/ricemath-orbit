function [result, err] = departure_delta_v(r, v_inf, mu)
    % DEPARTURE_DELTA_V C library departure_delta_v.
    % Usage: result = ricemath.orbit.departure_delta_v(r, v_inf, mu)
    % Inputs: r, v_inf, mu. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Measured: scalar structs with value and std_dev may replace numbers; the result
    % is a struct with value, std_dev and gradient (see docs/matlab.md).
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'departure_delta_v', r, v_inf, mu);
end
