function [result, err] = repeat_ground_track_semi_major_axis(revs, days, omega, mu)
    % REPEAT_GROUND_TRACK_SEMI_MAJOR_AXIS C library repeat_ground_track_semi_major_axis.
    % Usage: result = ricemath.orbit.repeat_ground_track_semi_major_axis(revs, days, omega, mu)
    % Inputs: revs, days, omega, mu. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'repeat_ground_track_semi_major_axis', revs, days, omega, mu);
end
