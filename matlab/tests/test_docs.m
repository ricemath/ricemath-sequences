function test_docs(document)
    % TEST_DOCS Check the documented script, output lines and complete API list.
    % Usage: test_docs(document); omitted text reads docs/matlab.md; no output.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    marker = '<!-- expected output of matlab/examples/example.m -->';
    blocks = regexp(document, '```matlab\n([\s\S]*?)\n```', 'tokens');
    script = strtrim(fileread('matlab/examples/example.m'));
    matches = cellfun(@(block) strcmp(block{1}, script), blocks);
    assert(sum(matches), 1, 'Document must contain the exact example script');
    start = strfind(document, marker);
    assert(numel(start), 1, 'Expected one example output marker');
    block = regexp(document(start:end), '```text\n([\s\S]*?)\n```', 'tokens', 'once');
    assert(~isempty(block) && ~isempty(block{1}), 'Missing example output');
    expected = strsplit([block{1} sprintf('\n')], sprintf('\n'));
    actual = strsplit(evalc(script), sprintf('\n'));
    assert(numel(actual), numel(expected), 'Example output line count differs');
    for line = 1:numel(expected)
        assert(strcmp(actual{line}, expected{line}), ...
               'Example output line %d: expected "%s", got "%s"', ...
               line, expected{line}, actual{line});
    end
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(listed), sprintf('\n'));
    headings = {'Install', 'Quick start', 'Functions', 'Errors', 'Number types', ...
                'Accuracy', 'Release notes', 'Help', 'Technical notes'};
    positions = zeros(size(headings));
    for index = 1:numel(headings)
        position = strfind(document, [sprintf('\n## ') headings{index} sprintf('\n')]);
        assert(numel(position) == 1, 'Missing or repeated section %s', headings{index});
        positions(index) = position;
    end
    assert(all(diff(positions) > 0), 'User sections are out of order');
    sections = regexp(document, '\n### `([a-z_0-9]+)`\n([\s\S]*?)(?=\n### |\n## )', 'tokens');
    assert(numel(sections) == 39, 'Expected all functions and version helper');
    fields = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'};
    for index = 1:numel(sections)
        for field = 1:numel(fields)
            assert(~isempty(strfind(sections{index}{2}, ['**' fields{field} ':**'])), ...
                   'Function %s omits %s', sections{index}{1}, fields{field});
        end
    end
    assert(~isempty(regexp(strtrim(document), '<!-- user-page -->$', 'once')));
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ['`rm_sequences_' names{index} '`'])), ...
               'Document omits C export %s', names{index});
        assert(~isempty(strfind(document, ['`ricemath.sequences.' names{index} '('])), ...
               'Document omits MATLAB call %s', names{index});
    end
end

%!test
%! % Given the document, when checked, the script, output and API list agree.
%! test_docs();
%!test
%! % Given one changed output line, when checked, the failure names that line.
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! changed = [document(1:start-1), strrep(document(start:end), ...
%!            'fibonacci(10) = 55', 'fibonacci(10) = changed')];
%! fail('test_docs(changed)', 'Example output line 1');
