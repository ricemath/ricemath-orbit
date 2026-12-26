function [result, err] = cw_two_impulse(state, n, tof)
    % CW_TWO_IMPULSE C library cw_two_impulse.
    % Usage: result = ricemath.orbit.cw_two_impulse(state, n, tof)
    % Inputs: state, n, tof. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'cw_two_impulse', state, n, tof);
end
