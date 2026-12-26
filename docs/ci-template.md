# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` come from a template. The fetched template files are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.
The last column gives the value of this library.

| Name | Meaning | Files | Value here |
| --- | --- | --- | --- |
| `LIB_CRATE` | Name of the main crate | `release-ci.yml` | `ricemath-units-glue` |
| `LIB_CAPI_PACKAGE` | Cargo package of the C library | all three | `ricemath-units-glue-capi` |
| `LIB_CAPI_FILE` | File stem of the C library | `release-ci.yml`, `c-release.yml` | `ricemath_units_glue_capi` |
| `LIB_HEADER` | Name of the C header | `c-release.yml` | `ricemath_unitsglue.h` |
| `LIB_WASM_PACKAGE` | Cargo package of the wasm crate | `release-ci.yml`, `wheels.yml` | `ricemath-units-glue-wasm` |
| `LIB_PYTHON_PACKAGE` | Name of the Python package | `release-ci.yml`, `wheels.yml` | `pyrmathunitsglue` |
| `LIB_REPLAY_EXAMPLE` | Example that writes the fixture replay | `release-ci.yml`, `wheels.yml` | `fixture_results` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/check_pypi_publish.py` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

`release-ci.yml` tests the core crate from the unpacked `.crate` file on each system (`cargo package`, unpack, `cargo test`); the emulated job uses `.github/cross.toml` with `runner = "native"` for s390x and powerpc64le. Other crates of the workspace run their function tests from the checkout.
