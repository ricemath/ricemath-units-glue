"""Gate check: the Python package version equals the crate version.

Reads `version` of [package] in the root Cargo.toml and `version` of [project] in
python/pyproject.toml and fails when they differ. Usage: check_python_version.py [ROOT]
(default: the current directory).
"""

import sys
import tomllib
from pathlib import Path
from typing import NoReturn


def fail(message: str) -> NoReturn:
    """Stop the check with a message on stderr and exit status 1."""
    raise SystemExit("python version: " + message)


def read_version(path: Path, table: str) -> str:
    """Return the non-empty `version` string of `table` in the TOML file at `path`."""
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        fail("cannot read " + str(path) + ": " + str(error))
    version = data.get(table, {}).get("version")
    if not isinstance(version, str) or not version:
        fail(str(path) + " has no " + table + " version")
    return version


def main() -> None:
    """Compare the version of python/pyproject.toml with the version of the root Cargo.toml."""
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path()
    crate = read_version(root / "Cargo.toml", "package")
    python = read_version(root / "python" / "pyproject.toml", "project")
    if crate != python:
        fail(
            "python/pyproject.toml version " + python + " differs from Cargo.toml version " + crate
        )
    print("python version: python/pyproject.toml and Cargo.toml both state " + crate)


main()
