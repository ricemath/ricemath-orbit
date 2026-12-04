function test_docs(document)
    % TEST_DOCS Keep the documented example and API equal to the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    source = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, fileread(script)), source)), ...
           'The MATLAB example block differs from matlab/examples/example.m');
    block = regexp(document, ...
                   ['<!-- expected output of matlab/examples/example.m -->\s*' ...
                    '```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'Missing documented example output');
    actual = evalc('eval(fileread(script))');
    expected_lines = strsplit(block{1}, '\n');
    actual_lines = strsplit(actual, '\n');
    assert(numel(expected_lines) == numel(actual_lines), 'Example output line count differs');
    for line = 1:numel(expected_lines)
        assert(strcmp(expected_lines{line}, actual_lines{line}), ...
               sprintf('Example output line %d: expected "%s", got "%s"', ...
                       line, expected_lines{line}, actual_lines{line}));
    end
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(listing), '\n')
        assert(~isempty(strfind(document, ['`ricemath.orbit.' name{1} '('])), ...
               ['Missing documented function: ' name{1}]);
    end
end

%!test
%! % Given the checkout, when checked, then source, output and API match the document.
%! test_docs();

%!test
%! % Given changed output, when checked, then the failure names the changed line.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, sprintf('\ntrue_from_mean: '), ...
%!                   sprintf('\ntrue_from_mean: changed '));
%! fail('test_docs(document)', 'Example output line 1:');
