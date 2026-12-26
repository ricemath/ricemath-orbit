function [result, err] = edelbaum_delta_v(v0, vf, di)
    % EDELBAUM_DELTA_V C library edelbaum_delta_v.
    % Usage: result = ricemath.orbit.edelbaum_delta_v(v0, vf, di)
    % Inputs: v0, vf, di. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'edelbaum_delta_v', v0, vf, di);
end
