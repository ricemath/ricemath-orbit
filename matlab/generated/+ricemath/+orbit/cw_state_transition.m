function [result, err] = cw_state_transition(n, t)
    % CW_STATE_TRANSITION C library cw_state_transition.
    % Usage: result = ricemath.orbit.cw_state_transition(n, t)
    % Inputs: n, t. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'cw_state_transition', n, t);
end
