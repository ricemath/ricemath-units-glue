#!/usr/bin/env bash
# Copies the licence files of the repository root into python/, so that maturin puts them in the wheel.
# Run from the repository root before `maturin build`. Stops when one of the root files is missing.
set -euo pipefail

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences.sh: $name is missing in $(pwd)" >&2
    exit 1
  fi
done

cp LICENSE-MIT LICENSE-APACHE NOTICE python/
