function [result, err] = cr3bp_acceleration(r, v, m)
    % CR3BP_ACCELERATION C library cr3bp_acceleration.
    % Usage: result = ricemath.orbit.cr3bp_acceleration(r, v, m)
    % Inputs: r, v, m. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'cr3bp_acceleration', r, v, m);
end
