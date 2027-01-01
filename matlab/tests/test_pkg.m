function test_pkg()
    % Given build_pkg, when the tarball is installed, then one call works.
    % Copyright (c) 2026 Kevin J. Rice
    root = repo_root();
    addpath(fullfile(root, 'matlab', 'pkg'));
    before = tree_stamp(root);
    % The gate may set TMPDIR inside the checkout; package staging forbids it.
    out_dir = tempname('/tmp');
    prefix = tempname();
    list_file = [tempname(), '.db'];
    mex_file = fullfile(root, 'target', 'matlab', 'ricemath_unitsglue_mex.mex');
    assert(exist(mex_file, 'file') ~= 0, 'missing MEX file');
    mkdir(prefix);
    prefix = canonicalize_file_name(prefix);
    [old_prefix, old_arch] = pkg('prefix');
    old_list = pkg('local_list');
    had_list = exist(old_list, 'file') == 2;
    saved_path = path();
    cleaner = onCleanup(@() restore_pkg(saved_path, out_dir, prefix, list_file, ...
                                        old_prefix, old_arch, old_list, had_list));
    addpath(fullfile(root, 'matlab', 'src'), ...
            fullfile(root, 'matlab', 'generated'), fullfile(root, 'target', 'matlab'));
    tarball = build_pkg(out_dir, mex_file);
    assert(exist(tarball, 'file') == 2, 'tarball was not written');
    assert(strncmp([tarball, filesep], [out_dir, filesep], numel(out_dir) + 1));
    pkg('prefix', prefix, prefix);
    pkg('local_list', list_file);
    pkg('install', '-local', tarball);
    expected = ricemath.unitsglue.convert_text(3, 'ft', 'm');
    drop_checkout(root);
    pkg('load', 'ricemath-unitsglue');
    located = which('ricemath.unitsglue.convert_text');
    assert(~isempty(strfind(located, prefix)), 'installed package was not called');
    actual = ricemath.unitsglue.convert_text(3, 'ft', 'm');
    assert(actual, expected);
    % Given the installed helper, when a table is converted, then it uses the installed gateway.
    table = ricemath_unitsglue_convert_table([3, 1], {'ft', 'kg'}, 'm');
    assert(table.values(1), expected);
    assert(table.converted, 1);
    assert(table.failed, 1);
    after = tree_stamp(root);
    assert(strcmp(before, after), 'package test wrote into the source tree');
end

function root = repo_root()
    % Resolve the repository root from this test file.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = canonicalize_file_name(fullfile(here, '..', '..'));
end

function stamp = tree_stamp(root)
    % List source-tree files with size and mtime, skipping build metadata.
    % Copyright (c) 2026 Kevin J. Rice
    command = sprintf(['find "%s" -path "%s/target" -prune -o ', ...
                       '-path "%s/.git" -prune -o -type f ', ...
                       '-printf "%%p %%s %%T@\\n" | sort'], root, root, root);
    [status, stamp] = system(command);
    assert(status == 0, 'tree listing failed');
end

function drop_checkout(root)
    % Remove checkout gateway directories so the installed package is used.
    % Copyright (c) 2026 Kevin J. Rice
    names = {fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
             fullfile(root, 'target', 'matlab')};
    wanted = cell(1, numel(names));
    for index = 1:numel(names)
        wanted{index} = canonicalize_file_name(names{index});
    end
    entries = strsplit(path(), pathsep());
    for index = 1:numel(entries)
        entry = entries{index};
        if isempty(entry)
            continue
        end
        full = canonicalize_file_name(entry);
        if ~isempty(full) && any(strcmp(full, wanted))
            rmpath(entry);
        end
    end
end

function restore_pkg(saved_path, out_dir, prefix, list_file, ...
                     old_prefix, old_arch, old_list, had_list)
    % Uninstall the temporary package and delete folders created for it.
    % Copyright (c) 2026 Kevin J. Rice
    try
        pkg('unload', 'ricemath-unitsglue');
    catch restore_error
        restore_error = restore_error.message;
    end
    try
        pkg('uninstall', 'ricemath-unitsglue');
    catch restore_error
        restore_error = restore_error.message;
    end
    path(saved_path);
    try
        pkg('prefix', old_prefix, old_arch);
    catch restore_error
        restore_error = restore_error.message;
    end
    try
        pkg('local_list', old_list);
    catch restore_error
        restore_error = restore_error.message;
    end
    if ~had_list && exist(old_list, 'file') == 2
        delete(old_list);
    end
    if isfolder(out_dir)
        rmdir(out_dir, 's');
    end
    if isfolder(prefix)
        rmdir(prefix, 's');
    end
    if exist(list_file, 'file') == 2
        delete(list_file);
    end
end

%!test
%! test_pkg();
