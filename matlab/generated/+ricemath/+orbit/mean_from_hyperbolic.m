function result = mean_from_hyperbolic(hyperbolic_anomaly, e)
    % MEAN_FROM_HYPERBOLIC C library mean_from_hyperbolic.
    % Usage: result = ricemath.orbit.mean_from_hyperbolic(hyperbolic_anomaly, e)
    % Inputs: hyperbolic_anomaly, e. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orbit_call('mean_from_hyperbolic', hyperbolic_anomaly, e);
end
