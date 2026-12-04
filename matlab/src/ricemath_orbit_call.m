function [result, err] = ricemath_orbit_call(outputs, name, varargin)
    % RICEMATH_ORBIT_CALL Call the shared MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_orbit_mex(name, varargin{:});
    if isempty(err)
        return
    end
    switch err.kind_name
        case 'invalid_input'
            err.message = ['invalid input ' err.field ': ' err.reason];
        case 'no_value'
            err.message = ['no value: ' err.reason];
        case 'no_convergence'
            err.message = ['no convergence: ' err.reason];
        otherwise
            err.message = err.reason;
    end
    if outputs < 2
        error(['ricemath:orbit:' err.kind_name], '%s', err.message);
    end
end
