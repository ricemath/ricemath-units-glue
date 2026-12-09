# Install pyrmathunitsglue

## Install from PyPI

Use pip to install the package:

```sh
pip install pyrmathunitsglue
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The package has no runtime dependency.
Each wheel is an abi3 wheel with the tag `cp311-abi3`.
One wheel works with Python 3.11 and with all later versions on the same platform.
[docs/python-wheels.md](python-wheels.md) lists the platforms.

## Use a virtual environment

On Linux and macOS, make and use a virtual environment as follows:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathunitsglue
```

On Windows, use these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathunitsglue
```

## Check the install

Run this program.
It uses functions of the example in the package readme:

```python
import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
print(f"{glue.convert(3.0, foot, metre):.15g}")
```

The program prints `0.9144`.

## Build from source

Build from source when no wheel matches your platform.
The workflow builds no source distribution, so use a copy of the repository.
Use the Rust toolchain of `rust-toolchain.toml`.
That file selects the `stable` channel with the components `clippy` and `rustfmt`.
Install `maturin` as well (`maturin>=1.5,<2`).

Build the wheel with the command that `tools/gate.sh` runs.
Run it from the root of the repository:

```sh
cd python
CARGO_TARGET_DIR=../target/pyo3 maturin build --release --offline --locked --out ../target/wheels
```

Remove `--offline` when the build must download crates.
Install the wheel that the command writes to `target/wheels`:

```sh
pip install target/wheels/pyrmathunitsglue-0.1.1-cp311-abi3-*.whl
```

## Point the package at your own C library

A wheel uses the compiled module `pyrmathunitsglue._native_pyo3`.
The module does not need the C library.
The package uses the ctypes layer only when it cannot import the module.
For example, this happens when you use the `python/` folder of a repository copy.
The ctypes layer needs the C library of `capi/`.

Build the C library from the root of the repository:

```sh
cargo build --release --locked -p ricemath-units-glue-capi
```

The ctypes layer loads the library in this order:

1. The file that the environment variable `RICEMATH_UNITS_GLUE_LIB` names.
2. The library in the package folder `pyrmathunitsglue/_lib/`.
3. The library in `target/release/` of a repository copy.

When `RICEMATH_UNITS_GLUE_LIB` is set, the package tries only that file.
Set the variable to the full path of your own build:

```sh
export RICEMATH_UNITS_GLUE_LIB=/full/path/of/libricemath_units_glue_capi.so
```

The file is `libricemath_units_glue_capi.so` on Linux.
It is `libricemath_units_glue_capi.dylib` on macOS and `ricemath_units_glue_capi.dll` on Windows.

## Error: library not found

When the ctypes layer finds no library, the import raises `LibraryNotFoundError`.
The message names the variable and the two paths that the package tried.
The message has this form:

```text
RICEMATH_UNITS_GLUE_LIB=None; wheel library=<path>; repository library=<path>: <reason>
```

To fix the error, build the C library and set `RICEMATH_UNITS_GLUE_LIB`.

## Uninstall

Use pip to remove the package:

```sh
pip uninstall pyrmathunitsglue
```
