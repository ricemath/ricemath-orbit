function test_relative()
    % TEST_RELATIVE Replay tests/data/relative.tsv with the tolerance of tests/relative.rs.
    % Given the reference rows, when each function runs, then it is within k * eps * scale of
    % the oracle, or raises the named error kind. Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'relative.tsv')), "\n");
    rows = 0;
    errors = 0;
    header = true;
    for index = 1:numel(lines)
        line = lines{index};
        if isempty(line) || line(1) == '#'
            continue
        end
        if header
            header = false;
            continue
        end
        f = strsplit(line, "\t");
        assert(numel(f) == 14, ['malformed row: ' line]);
        cells = f(3:10);
        a = cellfun(@str2double, cells(~strcmp(cells, '-')));
        rows = rows + 1;
        if strcmp(f{11}, '-')
            got = relative_value(f{1}, f{2}, a);
            oracle = str2double(f{12});
            tolerance = str2double(f{14}) * eps * str2double(f{13});
            assert(abs(got - oracle) <= tolerance, ['value differs: ' line]);
        else
            errors = errors + 1;
            kind = 'invalid_input';
            if strcmp(f{11}, '!')
                kind = 'no_value';
            end
            raised = '';
            try
                relative_value(f{1}, f{2}, a);
            catch caught
                raised = caught.identifier;
            end
            assert(strcmp(raised, ['ricemath:orbit:' kind]), ['wrong error ' raised ': ' line]);
        end
    end
    assert(rows > 500 && errors > 10, 'row counts');
    % Given a negative acceleration, when the call runs, then the error is invalid_input.
    raised = '';
    try
        ricemath.orbit.constant_acceleration_time(1, -1);
    catch caught
        raised = caught.identifier;
    end
    assert(strcmp(raised, 'ricemath:orbit:invalid_input'), 'negative acceleration');
end

function value = relative_value(name, variant, a)
    digit = @(k) double(variant(k)) - 48;
    switch name
        case 'cw_state_transition'
            m = ricemath.orbit.cw_state_transition(a(1), a(2));
            value = m.(sprintf('m%d%d', digit(1) + 1, digit(2) + 1));
        case 'cw_propagate'
            s = ricemath.orbit.cw_propagate(pair(a), a(1), a(2));
            both = [s.r(:); s.v(:)];
            value = both(digit(1) + 1);
        case 'cw_two_impulse'
            s = ricemath.orbit.cw_two_impulse(pair(a), a(1), a(2));
            field = 'v2';
            if strncmp(variant, 'dv1', 3)
                field = 'v1';
            end
            vec = s.(field);
            value = vec(digit(4) + 1);
        case 'repeat_ground_track_semi_major_axis'
            value = ricemath.orbit.repeat_ground_track_semi_major_axis(a(1), a(2), a(3), a(4));
        otherwise
            args = num2cell(a);
            value = ricemath.orbit.(name)(args{:});
    end
end

function s = pair(a)
    s = struct('r', reshape(a(3:5), 3, 1), 'v', reshape(a(6:8), 3, 1));
end
