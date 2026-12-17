#!/usr/bin/env bash
# Builds and tests the Fortran package against target/release of the C library.
# Run: fortran/run_tests.sh   (build the library first: cargo build --release -p ricemath-units-glue-capi)
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root="$(cd "${BASH_SOURCE[0]%/*}/.." && pwd)"
lib="$root/target/release"
cd "$root/fortran"
flags="-Wall -Wextra -Werror"
link="-L$lib -Wl,-rpath,$lib"
fpm test --flag "$flags" --link-flag "$link"
fpm run --example example --flag "$flags" --link-flag "$link"
