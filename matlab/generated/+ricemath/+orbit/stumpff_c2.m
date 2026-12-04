function result = stumpff_c2(psi)
    % STUMPFF_C2 C library stumpff_c2.
    % Usage: result = ricemath.orbit.stumpff_c2(psi)
    % Inputs: psi. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orbit_call('stumpff_c2', psi);
end
% deliberate drift probe
