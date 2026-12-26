function test_three_body()
    % TEST_THREE_BODY Replay tests/data/three_body.tsv through the MATLAB package.
    % Copyright (c) 2026 Kevin J. Rice
    assert(check_table() > 500);
end

function value = pick(result, index)
    % Flatten the r and v parts of a state result and take one component.
    flat = [result.r(:); result.v(:)];
    value = flat(index);
end

function value = row_value(name, variant, a)
    % Evaluate one row of the table with the package function of that name.
    cov = zeros(36, 1);
    cov([1, 8, 15, 22, 29, 36]) = [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12];
    cov([4, 19]) = 3e-10;
    cov([11, 26]) = -5e-10;
    covariance = struct('m', cov);
    state = struct('r', a(1:3)', 'v', a(4:6)');
    first = str2double(variant(1));
    at = 6 * first + str2double(variant(end)) + 1;
    switch name
        case 'lagrange_points'
            points = ricemath.orbit.lagrange_points(a(1));
            parts = {points.l1, points.l2, points.l3, points.l4, points.l5};
            value = parts{str2double(variant(2))}(1);
        case 'jacobi_constant'
            if variant(1) == 'L'
                points = ricemath.orbit.lagrange_points(a(1));
                parts = {points.l1, points.l2, points.l3, points.l4, points.l5};
                value = ricemath.orbit.jacobi_constant(parts{str2double(variant(2))}, ...
                                                       [0; 0; 0], a(1));
            else
                value = ricemath.orbit.jacobi_constant(a(1:3)', a(4:6)', a(7));
            end
        case 'cr3bp_acceleration'
            result = ricemath.orbit.cr3bp_acceleration(a(1:3)', a(4:6)', a(7));
            value = result.v(first + 1);
        case 'state_transition_matrix'
            result = ricemath.orbit.state_transition_matrix(state, a(7), a(8));
            value = result.m(at);
        case 'cr3bp_mass_ratio'
            value = ricemath.orbit.cr3bp_mass_ratio(a(1), a(2));
        case 'cr3bp_angular_rate'
            value = ricemath.orbit.cr3bp_angular_rate(a(1), a(2));
        case 'cr3bp_time_to_si'
            value = ricemath.orbit.cr3bp_time_to_si(a(1), a(2));
        case 'cr3bp_time_from_si'
            value = ricemath.orbit.cr3bp_time_from_si(a(1), a(2));
        case {'cr3bp_to_si', 'cr3bp_from_si'}
            value = pick(ricemath.orbit.(name)(state, a(7), a(8)), first + 1);
        case 'propagate_covariance'
            result = ricemath.orbit.propagate_covariance(state, covariance, a(7), a(8));
            value = result.m(at);
        case 'propagate_covariance_with_noise'
            result = ricemath.orbit.propagate_covariance_with_noise(state, covariance, ...
                                                                    covariance, a(7), a(8));
            value = result.m(at);
        otherwise
            error('unknown function %s', name);
    end
end

function rows = check_table()
    % Compare every row with the oracle within 64 eps of its scale.
    lines = strsplit(fileread('tests/data/three_body.tsv'), "\n");
    rows = 0;
    for index = 5:numel(lines)
        if isempty(lines{index})
            continue
        end
        f = strsplit(lines{index}, "\t");
        a = str2double(f(3:10));
        a(isnan(a)) = 0;
        oracle = str2double(f{11});
        scale = str2double(f{12});
        name = f{1};
        if any(strcmp(name, {'state_transition_matrix', 'propagate_covariance', ...
                             'propagate_covariance_with_noise'}))
            bound = scale;
        elseif any(strcmp(name, {'lagrange_points', 'jacobi_constant', 'cr3bp_acceleration'}))
            bound = max(abs(oracle), 1);
        else
            bound = abs(oracle);
        end
        tol = 64 * eps * bound;
        got = double(row_value(name, f{2}, a));
        assert(abs(got - oracle) <= tol, sprintf('%s %s: %.17g vs %.17g', name, f{2}, got, oracle));
        rows = rows + 1;
    end
end

%!test
%! % Given the oracle table, when each f64 row runs, then it is within 64 eps of the oracle.
%! test_three_body();

%!test
%! % Given an invalid input, when the call runs, then the error names the argument.
%! [~, err] = ricemath.orbit.cr3bp_mass_ratio(1, 2);
%! assert(err.field, 'm2');
%! single_result = ricemath.orbit.cr3bp_mass_ratio(single(1), single(1));
%! assert(class(single_result), 'single');
%! assert(double(single_result), 0.5);
