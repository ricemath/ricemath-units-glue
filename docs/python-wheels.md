# pyrmathunitsglue wheels

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds the wheels with maturin.

## Platforms

| Operating system | CPU | Rust target | Wheel platform tag | Python and ABI tag |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `x86_64-unknown-linux-gnu` | `manylinux` | `cp311-abi3` |
| Linux (glibc) | aarch64 | `aarch64-unknown-linux-gnu` | `manylinux` | `cp311-abi3` |
| macOS | x86_64 | `x86_64-apple-darwin` | `macosx` (x86_64) | `cp311-abi3` |
| macOS | arm64 | `aarch64-apple-darwin` | `macosx` (arm64) | `cp311-abi3` |
| Windows | AMD64 | `x86_64-pc-windows-msvc` | `win_amd64` | `cp311-abi3` |

The workflow does not build a `musllinux` wheel.
The Linux builds use the setting `manylinux: auto`.
The workflow and `pyproject.toml` do not set a minimum glibc version or macOS version.
The file name of a wheel shows its full platform tag.

## Contents of a wheel

A wheel contains these parts:

- The compiled pyo3 module `pyrmathunitsglue._native_pyo3`, which contains the Rust core.
- The Python files of the package: `__init__.py`, `_errors.py`, `_functions.py` and `_native.py`.
- The type stub `_native_pyo3.pyi`.
- The marker file `py.typed`.

The files `_errors.py`, `_functions.py` and `_native.py` are the ctypes layer.
A wheel does not contain the C library that the ctypes layer needs.

## Runtime dependencies

The package has no runtime dependency.

## Source distribution

The workflow does not build a source distribution.
To build from source, see the [install instructions](python-install.md#build-from-source).

## How the workflow runs

The workflow starts on a tag `v*` or by hand.
For each platform, it does these steps:

1. It builds one wheel.
2. It installs the wheel.
3. It compares the results of the installed wheel with the results of the Rust core.
4. It saves the wheel as a workflow artifact.

The workflow has no step that uploads a wheel to a package index.
