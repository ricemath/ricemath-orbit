function [result, err] = cr3bp_mass_ratio(m1, m2)
    % CR3BP_MASS_RATIO C library cr3bp_mass_ratio.
    % Usage: result = ricemath.orbit.cr3bp_mass_ratio(m1, m2)
    % Inputs: m1, m2. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'cr3bp_mass_ratio', m1, m2);
end
