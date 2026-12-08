# Releasing pyrmathunitsglue to PyPI

The Python package `pyrmathunitsglue` is published by the `publish` job of `.github/workflows/wheels.yml`.
The job runs only when a tag `py-v<version>` is pushed. It uses PyPI trusted publishing: there is no
token and no secret in the repository.

## One-time setup: the trusted publisher

Create a trusted publisher on PyPI for the project `pyrmathunitsglue` with these fields:

- PyPI project: `pyrmathunitsglue`
- Owner: `ricemath`
- Repository: `ricemath-units-glue`
- Workflow: `wheels.yml`
- Environment: `pypi`

The publisher must exist before the first tag is pushed.

## Release steps

1. Bump `version` in `python/pyproject.toml` to the new version.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.0` for version `0.1.0`.
4. The `wheels` jobs build the wheels for each platform. The `publish` job checks that the version in
   `python/pyproject.toml` equals the tag, checks that every file in `dist` starts with
   `pyrmathunitsglue-`, and then uploads the wheels to PyPI.

A tag `v*` (the Rust crate) does not start this workflow.
