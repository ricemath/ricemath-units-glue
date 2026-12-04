function tarball = build_pkg(out_dir, mex_file)
    % Stage an Octave package under out_dir and write its tarball.
    % tarball = build_pkg(out_dir, mex_file)
    % Writes only under out_dir. Never writes into the source tree.
    % Copyright (c) 2026 Kevin J. Rice
    root = repo_root();
    out_dir = make_absolute_filename(out_dir);
    refuse_tree(root, out_dir);
    version = cargo_version(root);
    check_description(root, version);
    if ~isfolder(out_dir)
        mkdir(out_dir);
    end
    stage_name = ['ricemath-unitsglue-', version];
    stage = fullfile(out_dir, stage_name);
    if isfolder(stage)
        rmdir(stage, 's');
    end
    mkdir(stage);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), ...
             fullfile(stage, 'DESCRIPTION'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'LICENSE-MIT'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(stage, 'LICENSE-APACHE'));
    write_copying(root, stage);
    write_index(root, stage);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(stage, 'src'));
    [~, mex_name, mex_ext] = fileparts(mex_file);
    copyfile(mex_file, fullfile(stage, 'src', [mex_name, mex_ext]));
    mkdir(fullfile(stage, 'inst'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(stage, 'inst', '+ricemath'));
    plain = fullfile(out_dir, [stage_name, '.tar']);
    tar(plain, stage_name, out_dir);
    gzip(plain, out_dir);
    delete(plain);
    tarball = fullfile(out_dir, [stage_name, '.tar.gz']);
end

function root = repo_root()
    % Resolve the repository root from this file's folder.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = canonicalize_file_name(fullfile(here, '..', '..'));
end

function refuse_tree(root, out_dir)
    % Stop when out_dir is the source tree or a directory inside it.
    % Copyright (c) 2026 Kevin J. Rice
    prefix = [root, filesep];
    candidate = [out_dir, filesep];
    inside = numel(candidate) >= numel(prefix) && strncmp(candidate, prefix, numel(prefix));
    assert(~inside, 'refusing to write into the source tree');
end

function version = cargo_version(root)
    % Read the package version from the workspace Cargo.toml.
    % Copyright (c) 2026 Kevin J. Rice
    text = fileread(fullfile(root, 'Cargo.toml'));
    tokens = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
    assert(~isempty(tokens), 'Cargo.toml has no version');
    version = tokens{1};
end

function check_description(root, version)
    % Require DESCRIPTION Version to equal the Cargo.toml version.
    % Copyright (c) 2026 Kevin J. Rice
    text = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    tokens = regexp(text, '(?m)^Version:\s*(\S+)\s*$', 'tokens', 'once');
    assert(~isempty(tokens), 'DESCRIPTION has no Version');
    assert(strcmp(tokens{1}, version), 'DESCRIPTION Version differs from Cargo.toml');
end

function write_copying(root, stage)
    % Write COPYING from both licence files. Octave pkg requires that name.
    % Copyright (c) 2026 Kevin J. Rice
    mit = fileread(fullfile(root, 'LICENSE-MIT'));
    apache = fileread(fullfile(root, 'LICENSE-APACHE'));
    fid = fopen(fullfile(stage, 'COPYING'), 'w');
    assert(fid >= 0, 'cannot write COPYING');
    fprintf(fid, '%s', mit);
    if mit(end) ~= newline
        fprintf(fid, '\n');
    end
    fprintf(fid, '%s', apache);
    fclose(fid);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'LICENSE-MIT'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(stage, 'LICENSE-APACHE'));
end

function write_index(root, stage)
    % Write INDEX from the generator --list of bound MATLAB functions.
    % Copyright (c) 2026 Kevin J. Rice
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    command = sprintf('python3 -I "%s" --list', generator);
    [status, names] = system(command);
    assert(status == 0, 'gen_mex.py --list failed');
    listed = strsplit(strtrim(names), '\n');
    fid = fopen(fullfile(stage, 'INDEX'), 'w');
    assert(fid >= 0, 'cannot write INDEX');
    fprintf(fid, 'ricemath-unitsglue >> MATLAB and Octave bindings\n');
    fprintf(fid, 'Unit operations\n');
    for index = 1:numel(listed)
        fprintf(fid, ' ricemath.unitsglue.%s\n', listed{index});
    end
    fclose(fid);
end
