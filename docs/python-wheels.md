# pyrmathunitsglue wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each platform in this table.
Each wheel is an abi3 wheel for Python 3.11 and later.
Its Python tag is `cp311` and its ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux` |
| macOS | x86_64 | `macos-15-intel` | `macosx` |
| macOS | arm64 | `macos-15` | `macosx` |
| Windows | amd64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the Linux wheels.
The workflow builds no `musllinux` wheel.
The workflow does not set a minimum glibc version or a minimum macOS version.
The `pyproject.toml` file does not set one either.

A wheel file name has this form: `pyrmathunitsglue-<version>-cp311-abi3-<platform tag>.whl`.

## What is inside a wheel

A wheel for version 0.1.1 holds these parts:

- The compiled pyo3 module `pyrmathunitsglue._native_pyo3`.
  On Linux, the file is `pyrmathunitsglue/_native_pyo3.abi3.so`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- The package file `__init__.py`.
- The marker file `py.typed` and the stub file `_native_pyo3.pyi`.
- The package metadata and a software bill of materials in the folder `pyrmathunitsglue-0.1.1.dist-info`.

A wheel does not hold the C library of `capi/`.
The pyo3 module calls the Rust core directly.
At import time, the package uses the compiled module when it is present.
If the module is missing, the package uses the ctypes layer over the C library.
Both give the same function names, parameters and error classes.

## Dependencies

The wheel has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow builds no source distribution.
The gate builds one wheel with `maturin build`.
[docs/python-install.md](python-install.md) shows how to build from source.

## What the workflow tests

After each build, the workflow installs the wheel with `--no-deps --no-index`.
Then it runs the wheel tests in `python/pyo3/tests/wheel` and `python/tests/test_replay.py`.
It runs them from a folder outside the checkout.
The workflow keeps each wheel as a workflow artifact named `wheels-<name>`.

## How a version is released

The workflow `wheels.yml` starts on a push of a tag that matches `py-v*`, for example `py-v0.1.1`.
A Rust tag `v*` does not start it.
When you start the workflow by hand (`workflow_dispatch`), it builds and tests the wheels only.
On a `py-v*` tag, the job `publish` runs after the job `wheels`.
It downloads all `wheels-*` artifacts into `dist`.
It stops with an error if the version in `python/pyproject.toml` is not the tag without `py-v`.
It stops with an error if a file in `dist` does not start with `pyrmathunitsglue-`.
Then it uploads `dist` to PyPI.

The publish job uses PyPI trusted publishing (OpenID Connect).
It has the permission `id-token: write`.
It uses no token and no secret.
It runs in the GitHub environment `pypi`.
[docs/python-release.md](python-release.md) tells how to cut a release.
