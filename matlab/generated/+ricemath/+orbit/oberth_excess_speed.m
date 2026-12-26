function [result, err] = oberth_excess_speed(v_inf, dv, rp, mu)
    % OBERTH_EXCESS_SPEED C library oberth_excess_speed.
    % Usage: result = ricemath.orbit.oberth_excess_speed(v_inf, dv, rp, mu)
    % Inputs: v_inf, dv, rp, mu. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'oberth_excess_speed', v_inf, dv, rp, mu);
end
