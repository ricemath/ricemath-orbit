function [result, err] = hyperbolic_from_mean(mean_anomaly, e)
    % HYPERBOLIC_FROM_MEAN C library hyperbolic_from_mean.
    % Usage: result = ricemath.orbit.hyperbolic_from_mean(mean_anomaly, e)
    % Inputs: mean_anomaly, e. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Measured: scalar structs with value and std_dev may replace numbers; the result
    % is a struct with value, std_dev and gradient (see docs/matlab.md).
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'hyperbolic_from_mean', mean_anomaly, e);
end
