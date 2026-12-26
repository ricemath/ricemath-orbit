function test_relative()
    % TEST_RELATIVE Replay tests/data/relative.tsv through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    lines = strsplit(strtrim(fileread(fullfile(root, 'tests', 'data', 'relative.tsv'))), '\n');
    eps_value = 2.220446049250313e-16;
    rows = 0;
    errors = 0;
    seen = {};
    for index = 1:numel(lines)
        line = lines{index};
        if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
            continue
        end
        cells = strsplit(line, '\t', 'CollapseDelimiters', false);
        name = cells{1};
        variant = cells{2};
        numbers = str2double(cells(3:10));
        numbers = numbers(~strcmp(cells(3:10), '-'));
        [value, err] = call_row(name, variant, numbers);
        rows = rows + 1;
        seen{end + 1} = name; %#ok<AGROW>
        kind = cells{11};
        if strcmp(kind, '-')
            oracle = str2double(cells{12});
            tolerance = str2double(cells{14}) * eps_value * str2double(cells{13});
            assert(isempty(err), sprintf('line %d: %s', index, line));
            assert(abs(value - oracle) <= tolerance, sprintf('line %d: %s', index, line));
        else
            errors = errors + 1;
            assert(~isempty(err), sprintf('line %d: expected an error: %s', index, line));
            if strcmp(kind, '!')
                assert(strcmp(err.kind_name, 'no_value'), sprintf('line %d: %s', index, line));
            else
                assert(strcmp(err.kind_name, 'invalid_input') && strcmp(err.field, kind), ...
                       sprintf('line %d: %s', index, line));
            end
        end
    end
    assert(numel(unique(seen)) == 11, 'every function has rows');
    assert(errors > 0 && rows > errors, 'valid and invalid rows');
    fprintf('Octave relative: %d rows, %d error rows\n', rows, errors);
end

function [value, err] = call_row(name, variant, numbers)
    % Give the picked number of the result, or the error record.
    digit = double(variant) - double('0');
    value = [];
    state = [];
    if any(strcmp(name, {'cw_propagate', 'cw_two_impulse'}))
        state = struct('r', numbers(3:5).', 'v', numbers(6:8).');
    end
    switch name
        case 'cw_state_transition'
            [result, err] = ricemath.orbit.cw_state_transition(numbers(1), numbers(2));
            if isempty(err)
                matrix = reshape(result, 6, 6).';
                value = matrix(digit(1) + 1, digit(2) + 1);
            end
        case 'cw_propagate'
            [result, err] = ricemath.orbit.cw_propagate(state, numbers(1), numbers(2));
            if isempty(err)
                all_parts = [result.r; result.v];
                value = all_parts(digit(1) + 1);
            end
        case 'cw_two_impulse'
            [result, err] = ricemath.orbit.cw_two_impulse(state, numbers(1), numbers(2));
            if isempty(err)
                if strncmp(variant, 'dv1', 3)
                    burn = result.v1;
                else
                    burn = result.v2;
                end
                value = burn(digit(4) + 1);
            end
        otherwise
            function_handle = str2func(['ricemath.orbit.' name]);
            arguments = num2cell(numbers);
            [value, err] = function_handle(arguments{:});
    end
end

%!test
%! % Given the reference rows of tests/data/relative.tsv, when each function runs, then
%! % it agrees within the tolerance of the Rust test and each error row gives its error.
%! test_relative();

%!test
%! % Given a single input, when cw_propagate runs, then the result is single.
%! state = struct('r', single([100; -250; 40]), 'v', single([0.2; -0.1; 0.05]));
%! result = ricemath.orbit.cw_propagate(state, single(0.00113), single(1700));
%! assert(isa(result.r, 'single'));

%!test
%! % Given a zero mean motion, when cw_state_transition runs, then the error names n.
%! [result, err] = ricemath.orbit.cw_state_transition(0, 100);
%! assert(isempty(result));
%! assert(err.field, 'n');
