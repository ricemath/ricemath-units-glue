function failures = run_tests()
    % Run every Octave test block and return the number of failures.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        entry = files(index);
        path = fullfile(entry.folder, entry.name);
        [passed, total] = test(path, 'quiet');
        if passed < total
            printf('FAILED %s: %d of %d tests passed\n', path, passed, total);
            test(path, 'verbose');
        end
        failures = failures + total - passed;
    end
end
