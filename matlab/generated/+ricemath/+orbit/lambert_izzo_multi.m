function [result, err] = lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch)
    % LAMBERT_IZZO_MULTI C library lambert_izzo_multi.
    % Usage: result = ricemath.orbit.lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch)
    % Inputs: r1, r2, tof, mu, direction, revs, right_branch. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'lambert_izzo_multi', r1, r2, tof, mu, direction, revs, right_branch);
end
