function [result, err] = hill_drift_per_orbit(da)
    % HILL_DRIFT_PER_ORBIT C library hill_drift_per_orbit.
    % Usage: result = ricemath.orbit.hill_drift_per_orbit(da)
    % Inputs: da. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'hill_drift_per_orbit', da);
end
