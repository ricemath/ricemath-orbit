function test_izzo()
    % TEST_IZZO Replay the Izzo Lambert rows through the MATLAB wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    lines = strsplit(strtrim(fileread('tests/data/lambert_izzo.tsv')), '\n');
    lines = lines(~cellfun(@(line) strncmp(line, '#', 1), lines));
    columns = strsplit(lines{1}, '\t');
    checked = 0;
    for line = lines(2:end)
        row = cell2struct(strsplit(line{1}, '\t', 'CollapseDelimiters', false), columns, 2);
        if ~strcmp(row.error, '-')
            continue
        end
        r1 = str2double(strsplit(row.r1, ','))';
        r2 = str2double(strsplit(row.r2, ','))';
        direction = double(strcmp(row.direction, 'retrograde'));
        tof = str2double(row.tof);
        mu = str2double(row.mu);
        if strcmp(row.function, 'lambert_izzo')
            result = ricemath.orbit.lambert_izzo(r1, r2, tof, mu, direction);
        else
            % Column branch 0 is the larger Izzo x, so the call flag is 1.
            revs = str2double(row.revs);
            branch = double(strcmp(row.branch, '0'));
            result = ricemath.orbit.lambert_izzo_multi(r1, r2, tof, mu, direction, revs, branch);
        end
        parts = strsplit(row.variant, '/');
        axis = regexp(parts{end}, '^(v[12])_([xyz])$', 'tokens', 'once');
        vector = result.(axis{1});
        value = vector(find('xyz' == axis{2}));
        bound = str2double(row.k) * 2^-52 * str2double(row.scale);
        assert(abs(value - str2double(row.o)) <= bound);
        checked = checked + 1;
    end
    assert(checked > 900, sprintf("checked %d", checked));
end

%!test
%! % Given the Izzo table rows, when wrappers run, then each result meets the Rust bound.
%! test_izzo();
