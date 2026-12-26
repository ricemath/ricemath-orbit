function [result, err] = propagate_covariance_with_noise(state, cov, noise, dt, mu)
    % PROPAGATE_COVARIANCE_WITH_NOISE C library propagate_covariance_with_noise.
    % Usage: result = ricemath.orbit.propagate_covariance_with_noise(state, cov, noise, dt, mu)
    % Inputs: state, cov, noise, dt, mu. Real single/double arrays; singleton broadcasting.
    % Units: lengths L, times t, mu L^3/t^2, angles radians, rates radians/t.
    % Vectors: 3-by-... arrays. Struct inputs: scalar structs of arrays.
    % Output: numeric array or struct retaining the C field names and input shape.
    % Errors: ricemath:orbit:<C kind name>, with C detail field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'propagate_covariance_with_noise', state, cov, noise, dt, mu);
end
