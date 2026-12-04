function result = ricemath_orbit_call(name, varargin)
    % RICEMATH_ORBIT_CALL Call the shared MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orbit_mex(name, varargin{:});
end
