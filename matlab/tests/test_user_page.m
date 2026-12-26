function test_user_page(document)
    % TEST_USER_PAGE Run each printed user example through the MATLAB binding.
    % Usage: test_user_page(document); omitted text reads docs/matlab.md.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    pattern = ['```matlab\n((?:(?!\n```)[\s\S])*?)\n```\n\n' ...
               '(?:<!--[^\n]*-->\n|Printed result:\n\n)```text\n([\s\S]*?)\n```'];
    examples = regexp(document, pattern, 'tokens');
    assert(numel(examples) == 52, 'Expected all function and quick start examples');
    for index = 1:numel(examples)
        actual = evalc(examples{index}{1});
        expected = [examples{index}{2} sprintf('\n')];
        assert(strcmp(actual, expected), 'User example %d differs: %s', index, actual);
    end
    assert(~isempty(strfind(document, sprintf('## Number types\n\nThe core'))));
end

%!test
%! % Given all printed examples, when run, then every shown output agrees.
%! test_user_page();

%!test
%! % Given a changed output, when checked, then the extracted example fails.
%! document = fileread('docs/matlab.md');
%! changed = strrep(document, sprintf('```text\n203\n```'), sprintf('```text\nchanged\n```'));
%! assert(~strcmp(changed, document));
%! fail('test_user_page(changed)', 'User example');
