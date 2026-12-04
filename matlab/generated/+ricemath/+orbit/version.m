function [result, err] = version()
    % VERSION Return the C library version.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_call(nargout, 'version');
end
