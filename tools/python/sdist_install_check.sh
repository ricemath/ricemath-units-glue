#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Install the Python source package with no built C library, then replay the fixtures on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $sdist_dir, found ${#archives[@]}" >&2; exit 1; }
archive="${archives[0]}"

work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
trap 'rm -rf "$work"' EXIT
unset RICEMATH_UNITS_GLUE_LIB PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if "$py" -c "import maturin" 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/src"
  tar -xzf "$archive" -C "$work/src"
  project=("$work"/src/*)
  (cd "${project[0]}" && CARGO_TARGET_DIR="$work/target" maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/*.whl
fi

# Run from an empty folder, so that only the install is imported.
mkdir "$work/run"
cd "$work/run"
site="$("$py" -c "import pathlib, pyrmathunitsglue; print(pathlib.Path(pyrmathunitsglue.__file__).resolve().parent)")"
case "$site" in "$root"*) echo "the package loads from the repository: $site" >&2; exit 1 ;; esac
if [ -e "$site/_lib" ]; then
  echo "the install holds _lib/: $site/_lib" >&2
  exit 1
fi
"$py" - "$site" <<'PY'
import sys
from importlib.util import find_spec
from pathlib import Path

import pyrmathunitsglue._native as native

origin = Path(find_spec("pyrmathunitsglue._native_pyo3").origin).resolve()
loaded = Path(native.LIB._name).resolve()
if loaded != origin:
    raise SystemExit(f"the ctypes layer loaded {loaded}, not the module file {origin}")
print(f"ctypes layer loaded the module file {origin.name}")
PY
RICEMATH_UNITS_GLUE_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
echo "sdist install check: ok"
