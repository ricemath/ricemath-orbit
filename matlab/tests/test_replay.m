function test_replay(mode)
    % TEST_REPLAY Replay the native reference through public namespace wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        mode = 'all';
    end
    if strcmp(mode, 'fresh')
        fresh_o();
        return
    end
    path = getenv('RICEMATH_ORBIT_RESULTS');
    assert(~isempty(path), 'RICEMATH_ORBIT_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    [names, inputs, outputs] = catalog();
    rows = regexp(lines(1:end - 1), '\t', 'split');
    assert(all(cellfun(@numel, rows) == 8), 'R columns');
    cells = vertcat(rows{:});
    assert(all(strcmp(cells(:, 1), 'R')), 'Expected R lines');
    numbers = str2double(cells(:, 3)) + 1;
    total = size(cells, 1);
    % Numbers 62 to 72 are functions that the MATLAB package does not offer yet.
    offered = numbers <= numel(names);
    cells = cells(offered, :);
    numbers = numbers(offered);
    assert(all(isfinite(numbers) & numbers == fix(numbers) & ...
               numbers >= 1 & numbers <= numel(names)), 'Unknown function number');
    assert(all(ismember(cells(:, 2), {'f64', 'f32'})), 'Unknown precision');
    for precision = {'f64', 'f32'}
        assert(isequal(unique(numbers(strcmp(cells(:, 2), precision{1}))), ...
                       (1:numel(names)).'), 'Every function needs both precisions');
    end
    ending = regexp(lines{end}, '^END (\d+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing or malformed END');
    assert(total == str2double(ending{1}), 'Row count differs from END');
    assert(numel(unique(cells(:, 4))) == size(cells, 1), 'Duplicate case');
    bound = ricemath_orbit_mex('functions');
    % The relative-motion and low-thrust functions are replayed by test_relative.m.
    % The three-body and covariance functions are replayed by test_three_body.m.
    relative = {'hill_drift_per_orbit', 'hill_drift_rate', 'edelbaum_delta_v', ...
                'edelbaum_start_yaw', 'constant_acceleration_time', 'oberth_excess_speed', ...
                'ground_track_shift', 'cw_state_transition', 'cw_propagate', 'cw_two_impulse', ...
                'repeat_ground_track_semi_major_axis', ...
                'cr3bp_mass_ratio', 'cr3bp_angular_rate', 'cr3bp_time_to_si', ...
                'cr3bp_time_from_si', ...
                'cr3bp_to_si', 'cr3bp_from_si', 'cr3bp_acceleration', 'jacobi_constant', ...
                'lagrange_points', 'state_transition_matrix', 'propagate_covariance', ...
                'propagate_covariance_with_noise'};
    expected = unique([names, relative, {'tle_checksum', 'parse_tle', 'sgp4_init', 'version'}]);
    assert(isequal(expected(:).', sort(bound(:).')), 'Bound function coverage');
    selected = 1:size(cells, 1);
    if strcmp(mode, 'errors')
        keys = strcat(cells(:, 2), ':', cellstr(num2str(mod(str2double(cells(:, 7)), 256))));
        [unused, selected] = unique(keys);
        selected = selected(~strcmp(cells(selected, 7), '0'));
        assert(~isempty(selected), 'Fixture error kinds required');
    end
    differences = 0;
    status_differences = 0;
    for index = selected(:).'
        number = numbers(index);
        try
            replay_row(cells(index, :), names{number}, inputs{number}, ...
                       outputs{number}, strcmp(mode, 'errors'));
        catch err
            differences = differences + 1;
            status_differences = status_differences + strncmp(err.message, 'Status expected', 15);
            if differences <= 10
                fprintf('line %d %s (%s): %s\n', ...
                        index, names{number}, cells{index, 4}, err.message);
            end
        end
    end
    fprintf('Octave %s: %d rows, %d checked, %d differences\n', ...
            mode, size(cells, 1), numel(selected), differences);
    fprintf('Status differences: %d\n', status_differences);
    assert(differences == 0, 'Differing fixture rows');
end

function [names, inputs, outputs] = catalog()
    % Use the native producer's IDs and the generated C channel descriptions.
    source = fileread('wasm/src/lib.rs');
    block = regexp(source, 'FUNCTION_NAMES:[\s\S]*?= \[([\s\S]*?)\];', 'tokens', 'once');
    tokens = regexp(block{1}, 'c"([a-z0-9_]+)"', 'tokens');
    names = cellfun(@(part) part{1}, tokens, 'UniformOutput', false);
    table = fileread('matlab/generated/ricemath_orbit_mex_table.h');
    header = fileread('capi/include/ricemath_orbit.h');
    inputs = cell(size(names));
    outputs = cell(size(names));
    for index = 1:numel(names)
        inputs{index} = channels(table, ['in_' names{index}]);
        outputs{index} = channels(table, ['out_' names{index}]);
        signature = regexp(header, ['int32_t rm_orbit_' names{index} '\(([^;]+)\);'], ...
                           'tokens', 'once');
        parameters = strsplit(signature{1}, ',');
        for ch = 1:numel(inputs{index})
            argument = str2double(inputs{index}{ch}{1}) + 1;
            inputs{index}{ch}{4} = ~isempty(strfind(parameters{argument}, 'int32_t'));
        end
    end
end

function result = channels(table, name)
    block = regexp(table, [name '\[\] = \{([^;]+)\};'], 'tokens', 'once');
    result = regexp(block{1}, '\{(\d+), "([a-z0-9_]*)", (\d+)\}', 'tokens');
end

function values = decode(text)
    values = [];
    if ~strcmp(text, '-')
        assert(~isempty(regexp(text, '^[0-9a-f]{16}(,[0-9a-f]{16})*$', 'once')));
        values = hex2num(reshape(strrep(text, ',', ''), 16, []).').';
    end
end

function args = arguments_for(row, inputs)
    values = decode(row{5});
    args = {};
    offset = 0;
    for index = 1:numel(inputs)
        channel = inputs{index};
        argument = str2double(channel{1}) + 1;
        width = str2double(channel{3});
        value = values(offset + (1:width)).';
        if strcmp(row{2}, 'f32') && ~channel{4}
            value = single(value);
        end
        if isempty(channel{2})
            args{argument} = value;
        else
            if numel(args) < argument
                args{argument} = struct();
            end
            args{argument}.(channel{2}) = value;
        end
        offset = offset + width;
    end
    assert(offset, numel(values), 'Argument count');
end

function replay_row(row, name, inputs, outputs, throwing)
    args = arguments_for(row, inputs);
    call = str2func(['ricemath.orbit.' name]);
    [result, err] = call(args{:});
    status = str2double(row{7});
    if status == 0
        assert(isempty(err), 'Success error must be empty');
        actual = [];
        for index = 1:numel(outputs)
            field = outputs{index}{2};
            value = result;
            if ~isempty(field)
                value = result.(field);
            end
            assert((strcmp(row{2}, 'f64') && isa(value, 'double')) || ...
                   (strcmp(row{2}, 'f32') && isa(value, 'single')), 'Result precision');
            actual = [actual; double(value(:))];
        end
        expected = decode(row{6});
        assert(isequal(typecast(actual(:), 'uint64'), ...
                       typecast(expected(:), 'uint64')), 'Result bits');
        assert(row{8}, '-');
        return
    end
    assert(isempty(result), 'Error result must be empty');
    assert(err.status == status, 'Status expected %g, found %g', status, err.status);
    assert(err.code == status, 'Detail code');
    assert(err.set == 0, 'Fixture details have no numeric fields');
    kinds = {'invalid_input', 'no_value', 'no_convergence'};
    kind = mod(status, 256);
    assert(strcmp(err.kind_name, kinds{kind}), 'Error kind name');
    prefix = [strrep(kinds{kind}, '_', ' ') ': '];
    if kind == 1
        prefix = ['invalid input ' err.field ': '];
    end
    assert(strcmp(err.message, [prefix err.reason]), 'Rust Display text');
    field = err.field;
    if isempty(field)
        field = '-';
    end
    assert(field, row{8}, 'Detail field');
    assert(sort(fieldnames(err)), ...
           sort({'status'; 'code'; 'set'; 'kind_name'; 'field'; 'reason'; 'message'}));
    if throwing
        check_throw(call, args, err);
    end
end

function check_throw(call, args, expected)
    caught = false;
    try
        result = call(args{:});
    catch err
        caught = true;
        assert(err.identifier, ['ricemath:orbit:' expected.kind_name]);
        assert(err.message, expected.message);
    end
    assert(caught, 'One-output form must throw');
end

%!test
%! % Given native R rows, every public wrapper reproduces status, bits and detail.
%! test_replay();

%!test
%! % Given no reference path, replay fails with the environment variable name.
%! previous = getenv('RICEMATH_ORBIT_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_ORBIT_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_ORBIT_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_ORBIT_RESULTS', previous);
%! end_unwind_protect

function fresh_o()
    % Independent generator O values, not the native parity stream.
    lines = strsplit(strtrim(fileread('tests/sverif/generated/fresh_points.tsv')), '\n');
    lines = lines(~cellfun(@(line) strncmp(line, '#', 1), lines));
    columns = strsplit(lines{1}, '\t');
    [names, inputs, unused] = catalog();
    checked = 0;
    skipped = 0;
    for line = lines(2:end)
        cells = strsplit(line{1}, '\t');
        row = cell2struct(cells, columns, 2);
        number = find(strcmp(names, row.function));
        if isempty(number)
            skipped = skipped + 1;
            continue  % the MATLAB package does not offer this function yet
        end
        values = {};
        for index = 1:10
            text = row.(['a' num2str(index)]);
            if ~strcmp(text, '-')
                values{end + 1} = text;
            end
        end
        args = cellfun(@str2double, values);
        if strncmp(row.function, 'lambert', 7)
            lead = strsplit(strtok(row.variant, '/'), ':');
            args(end + 1) = strcmp(lead{1}, 'retrograde');
            if strcmp(row.function, 'lambert_multi')
                args(end + 1) = str2double(lead{2});
                args(end + 1) = strcmp(lead{3}, 'right');
            end
        end
        for precision = {'64', '32'}
            hex = num2hex(args(:)).';
            transport = strjoin(cellstr(reshape(hex(:), 16, []).'), ',');
            replay = {'R', ['f' precision{1}], '', '', transport};
            grouped = arguments_for(replay, inputs{number});
            call = str2func(['ricemath.orbit.' row.function]);
            [result, err] = call(grouped{:});
            assert(isempty(err));
            component = strsplit(row.variant, '/');
            component = component{end};
            if strcmp(row.function, 'lambert_min_energy')
                component = strrep(strrep(component, 'semi_major_axis', 'axis'), 'tof', 'time');
            end
            if ~strcmp(component, '-')
                axis = regexp(component, '^(.+)_([xyz])$', 'tokens', 'once');
                if isempty(axis)
                    result = result.(component);
                else
                    vector = result.(axis{1});
                    result = vector(find('xyz' == axis{2}));
                end
            end
            exponent = -52;
            if strcmp(precision{1}, '32')
                exponent = -23;
            end
            bound = str2double(row.k) * 2^exponent * str2double(row.(['scale' precision{1}]));
            assert(abs(double(result) - str2double(row.(['o' precision{1}]))) <= bound);
            checked = checked + 1;
        end
    end
    assert(checked == 2 * (numel(lines) - 1 - skipped));
end

%!test
%! % Given fresh independent O inputs, when wrappers run, then every component meets its bound.
%! test_replay('fresh');
