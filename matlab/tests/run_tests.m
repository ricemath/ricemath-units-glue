function failures = run_tests()
    % Run every Octave test block and return the number of failures.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        entry = files(index);
        [passed, total] = test(fullfile(entry.folder, entry.name), 'quiet');
        failures = failures + total - passed;
    end
end
