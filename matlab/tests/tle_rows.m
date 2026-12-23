function rows = tle_rows()
    % TLE_ROWS Read the rows of tests/data/tle.tsv; run from the repository root.
    % Copyright (c) 2026 Kevin J. Rice
    text = fileread(fullfile('tests', 'data', 'tle.tsv'));
    lines = strsplit(text, "\n");
    rows = {};
    for k = 1:numel(lines)
        if ~isempty(lines{k}) && lines{k}(1) ~= '#'
            rows{end + 1} = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
        end
    end
end
