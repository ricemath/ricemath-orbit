function test_replay(mode)
    % TEST_REPLAY Replay the native reference through public namespace wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        mode = 'all';
    end
    path = getenv('RICEMATH_ORBIT_RESULTS');
    assert(~isempty(path), 'RICEMATH_ORBIT_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    [names, inputs, outputs] = catalog();
    seen = false(2, numel(names));
    kinds = false(2, 256);
    cases = cell(1, numel(lines) - 1);
    differences = 0;
    for index = 1:numel(lines) - 1
        row = strsplit(lines{index}, '\t');
        assert(numel(row), 8, 'R columns');
        assert(strcmp(row{1}, 'R'), 'Expected R line before END');
        precision = find(strcmp(row{2}, {'f64', 'f32'}));
        assert(numel(precision), 1, 'Unknown precision');
        number = str2double(row{3}) + 1;
        assert(isfinite(number) && number == fix(number) && ...
               number >= 1 && number <= numel(names), 'Unknown function number');
        name = names{number};
        cases{index} = row{4};
        seen(precision, number) = true;
        status = str2double(row{7});
        if strcmp(mode, 'errors')
            kind = mod(status, 256) + 1;
            if status == 0 || kinds(precision, kind)
                continue
            end
            kinds(precision, kind) = true;
        end
        try
            replay_row(row, name, inputs{number}, outputs{number}, strcmp(mode, 'errors'));
        catch err
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d %s (%s): %s\n', index, name, row{4}, err.message);
            end
        end
    end
    ending = regexp(lines{end}, '^END (\d+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing or malformed END');
    assert(numel(lines) - 1, str2double(ending{1}), 'Row count differs from END');
    assert(numel(unique(cases)), numel(cases), 'Duplicate case');
    assert(all(seen(:)), 'Every bound function needs a row in each precision');
    bound = ricemath_orbit_mex('functions');
    assert(sort([names, {'version'}]), sort(bound), 'Bound function coverage');
    fprintf('Octave %s: %d rows, %d error kinds, %d differences\n', ...
            mode, numel(cases), nnz(kinds), differences);
    assert(differences, 0, 'Differing fixture rows');
end

function [names, inputs, outputs] = catalog()
    % Use the native producer's IDs and the generated C channel descriptions.
    source = fileread('wasm/src/lib.rs');
    block = regexp(source, 'FUNCTION_NAMES:[\s\S]*?= \[([\s\S]*?)\];', 'tokens', 'once');
    tokens = regexp(block{1}, 'c"([a-z0-9_]+)"', 'tokens');
    names = cellfun(@(part) part{1}, tokens, 'UniformOutput', false);
    table = fileread('matlab/generated/ricemath_orbit_mex_table.h');
    inputs = cell(size(names));
    outputs = cell(size(names));
    for index = 1:numel(names)
        inputs{index} = channels(table, ['in_' names{index}]);
        outputs{index} = channels(table, ['out_' names{index}]);
    end
end

function result = channels(table, name)
    block = regexp(table, [name '\[\] = \{([^;]+)\};'], 'tokens', 'once');
    result = regexp(block{1}, '\{(\d+), "([a-z0-9_]*)", (\d+)\}', 'tokens');
end

function values = decode(text)
    values = [];
    if ~strcmp(text, '-')
        parts = strsplit(text, ',');
        assert(all(cellfun(@(part) ~isempty(regexp(part, '^[0-9a-f]{16}$', 'once')), parts)));
        values = hex2num(char(parts)).';
    end
end

function args = arguments_for(row, inputs)
    values = decode(row{5});
    if strcmp(row{2}, 'f32')
        values = single(values);
    end
    args = {};
    offset = 0;
    for index = 1:numel(inputs)
        channel = inputs{index};
        argument = str2double(channel{1}) + 1;
        width = str2double(channel{3});
        value = values(offset + (1:width)).';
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
            assert(strcmp(class(value), strrep(row{2}, 'f64', 'double')) || ...
                   (strcmp(row{2}, 'f32') && isa(value, 'single')), 'Result precision');
            actual = [actual; double(value(:))];
        end
        assert(typecast(actual, 'uint64'), typecast(decode(row{6})(:), 'uint64'), 'Result bits');
        assert(row{8}, '-');
        return
    end
    assert(isempty(result), 'Error result must be empty');
    assert(err.status, status, 'Status');
    assert(err.code, status, 'Detail code');
    assert(err.set, 0, 'Fixture details have no numeric fields');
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
