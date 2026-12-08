# Install pyrmathunitsglue

Run this command:

```sh
pip install pyrmathunitsglue
```

## Python versions

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
A wheel uses the stable ABI (`cp311-abi3`).
Thus one wheel for each platform serves all these versions.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathunitsglue
```

On Windows, run these commands:

```bat
py -m venv .venv
.venv\Scripts\activate
python -m pip install pyrmathunitsglue
```

## Check the installation

Run this program:

```python
import pyrmathunitsglue as glue

print(f"32 degF in degC: {glue.convert_text(32.0, 'degF', 'degC'):.6g}")
```

The program prints this line:

```text
32 degF in degC: 0
```

## Build from source

Use this procedure when no wheel matches your platform.

You need a checkout of the [repository](https://github.com/ricemath/ricemath-units-glue).
You need Rust from rustup and maturin (version 1.5 or later, below 2).
The file `rust-toolchain.toml` selects the `stable` Rust channel.
The compiled module needs Rust 1.85 or later.

1. Go to the repository root.
2. Get the Rust dependencies:

```sh
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
```

3. Build the wheel:

```sh
cd python && maturin build --release --offline --locked --out ../target/wheels
```

4. Install the wheel file from `target/wheels/` with pip.

## Use a C library that you built

The package first imports its compiled module.
When that import fails, the package uses a ctypes layer over a C library.
A wheel does not contain this C library.

1. Build the library from the repository root:

```sh
cargo build --locked --release -p ricemath-units-glue-capi
```

2. Set `RICEMATH_UNITS_GLUE_LIB` to the full path of the library file.
3. Import the package.

The library file is in `target/release/`.
Its name depends on the operating system:

| Operating system | File name |
|---|---|
| Linux | `libricemath_units_glue_capi.so` |
| macOS | `libricemath_units_glue_capi.dylib` |
| Windows | `ricemath_units_glue_capi.dll` |

The variable has an effect only on the ctypes layer.

## When no library is found

The import raises `LibraryNotFoundError`, which is an `OSError`.
The message has this form:

```text
RICEMATH_UNITS_GLUE_LIB=<value>; wheel library=<file>; repository library=<file>: <system error>
```

The value is `None` when you did not set the variable.
When you set the variable, the package tries only that file.

## Uninstall

Run this command:

```sh
pip uninstall pyrmathunitsglue
```
