function test_docs()
    % Given the MATLAB document, when the example runs, then the text matches.
    % Copyright (c) 2026 Kevin J. Rice
    root = repo_root();
    doc_path = fullfile(root, 'docs', 'matlab.md');
    script_path = fullfile(root, 'matlab', 'examples', 'example.m');
    document = fileread(doc_path);
    script = fileread(script_path);
    assert(strcmp(fenced_block(document, 'matlab'), script), ...
           'docs/matlab.md matlab block differs from example.m');
    [expected, start] = expected_output(document);
    actual = evalc(sprintf('run("%s")', script_path));
    compare_lines(expected, actual, start);
    names = listed_functions(root);
    for index = 1:numel(names)
        token = ['`', names{index}, '`'];
        assert(~isempty(strfind(document, token)), ...
               'docs/matlab.md omits %s', names{index});
    end
end

function root = repo_root()
    % Resolve the repository root from this test file.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = canonicalize_file_name(fullfile(here, '..', '..'));
end

function code = fenced_block(document, lang)
    % Return the first fenced block of lang, including its trailing newline.
    % Copyright (c) 2026 Kevin J. Rice
    opener = ['```', lang, sprintf('\n')];
    at = strfind(document, opener);
    assert(~isempty(at), 'docs/matlab.md has no %s block', lang);
    body = document(at(1) + numel(opener):end);
    close_at = strfind(body, [sprintf('\n'), '```']);
    assert(~isempty(close_at), 'docs/matlab.md %s block is not closed', lang);
    code = body(1:close_at(1));
end

function [text, start] = expected_output(document)
    % Return the text block after the example marker and its first line number.
    % Copyright (c) 2026 Kevin J. Rice
    marker = '<!-- expected output of matlab/examples/example.m -->';
    at = strfind(document, marker);
    assert(numel(at) == 1, 'expected-output marker');
    tail = document(at(1) + numel(marker):end);
    opener = [sprintf('\n'), '```text', sprintf('\n')];
    assert(strncmp(tail, opener, numel(opener)), 'text block must follow the marker');
    body = tail(numel(opener) + 1:end);
    close_at = strfind(body, [sprintf('\n'), '```']);
    assert(~isempty(close_at), 'text block is not closed');
    text = body(1:close_at(1));
    head = document(1:at(1) - 1);
    start = numel(strfind(head, sprintf('\n'))) + 3;
end

function compare_lines(expected, actual, start)
    % Fail on the first different line and name that line of docs/matlab.md.
    % Copyright (c) 2026 Kevin J. Rice
    exp_lines = strsplit(expected, '\n');
    act_lines = strsplit(actual, '\n');
    count = max(numel(exp_lines), numel(act_lines));
    for index = 1:count
        assert(strcmp(line_at(act_lines, index), line_at(exp_lines, index)), ...
               'docs/matlab.md line %d', start + index - 1);
    end
    assert(strcmp(expected, actual), 'docs/matlab.md line %d', start);
end

function text = line_at(lines, index)
    % Return one split line, or empty when the other side is longer.
    % Copyright (c) 2026 Kevin J. Rice
    text = '';
    if index <= numel(lines)
        text = lines{index};
    end
end

function names = listed_functions(root)
    % Read the bound function names from the MATLAB generator.
    % Copyright (c) 2026 Kevin J. Rice
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, text] = system(sprintf('python3 -I "%s" --list', generator));
    assert(status == 0, 'gen_mex.py --list failed');
    names = strsplit(strtrim(text), '\n');
end

%!test
%! test_docs();
