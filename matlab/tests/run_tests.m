function failures = run_tests()
    % Run every Octave test block and return the number of failures.
    % Copyright (c) 2026 Kevin J. Rice

    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for entry = files'
        [passed, total] = test(fullfile(entry.folder, entry.name), 'quiet');
        failures = failures + total - passed;
    end
end
