function test_docs()
    % Given the MATLAB document, when the example runs, then the text matches.
    % Copyright (c) 2026 Kevin J. Rice
    root = repo_root();
    doc_path = fullfile(root, 'docs', 'matlab.md');
    script_path = fullfile(root, 'matlab', 'examples', 'example.m');
    document = fileread(doc_path);
    script = fileread(script_path);
    pairs = example_pairs(document);
    found = false;
    for index = 1:numel(pairs)
        % Run each example and compare its printed text with the block after it.
        found = found || strcmp(pairs(index).code, script);
        compare_lines(pairs(index).expected, evalc(pairs(index).code), pairs(index).start);
    end
    assert(found, 'docs/matlab.md matlab block differs from example.m');
    assert(numel(pairs) >= 15, 'docs/matlab.md has too few checked examples');
    names = listed_functions(root);
    for index = 1:numel(names)
        header = ['### `', names{index}, '`'];
        assert(~isempty(strfind(document, header)), ...
               'docs/matlab.md has no section for %s', names{index});
    end
end

function pairs = example_pairs(document)
    % Return each matlab block that a text block follows: code, expected output, line.
    % Copyright (c) 2026 Kevin J. Rice
    fence = '```';
    pattern = ['\n( *)', fence, 'matlab\n((?:(?!', fence, ').)*?)\n *', fence, ...
               '\s*(?:<!--[^\n]*-->\s*)?', fence, 'text\n((?:(?!', fence, ').)*?)\n *', fence];
    [tokens, extents] = regexp(document, pattern, 'tokens', 'tokenExtents');
    pairs = struct('code', {}, 'expected', {}, 'start', {});
    for index = 1:numel(tokens)
        indent = tokens{index}{1};
        code = strip_indent(tokens{index}{2}, indent);
        expected = strip_indent(tokens{index}{3}, indent);
        line = numel(strfind(document(1:extents{index}(3, 1) - 1), sprintf('\n'))) + 1;
        pairs(end + 1) = struct('code', [code, sprintf('\n')], ...
                                'expected', [expected, sprintf('\n')], 'start', line);
    end
end

function text = strip_indent(text, indent)
    % Remove the list indent that a nested block has.
    % Copyright (c) 2026 Kevin J. Rice
    if ~isempty(indent)
        text = regexprep(text, ['(^|\n)', indent], '$1');
    end
end

function root = repo_root()
    % Resolve the repository root from this test file.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = canonicalize_file_name(fullfile(here, '..', '..'));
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
