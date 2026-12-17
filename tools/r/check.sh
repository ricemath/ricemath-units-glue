#!/usr/bin/env bash
# Builds the C library, installs the R package of r/ into target/r/lib and runs its testthat tests.
# Offline. Run from anywhere after the C library is built: tools/r/check.sh
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
export PATH="$HOME/.local/rlang/bin:$PATH"
ROOT=$PWD
BUILD="$ROOT/target/r/build"
LIB="$ROOT/target/r/lib"
mkdir -p "$BUILD" "$LIB"
# A fresh copy of the sources, so the repository holds no object files.
tar -C "$ROOT" --exclude='*.o' --exclude='*.so' -cf - r | tar -C "$BUILD" -xf -
export RICEMATH_CAPI_INCLUDE="$ROOT/capi/include"
export RICEMATH_CAPI_LIB="$ROOT/target/release"
export RICEMATH_FIXTURES="$ROOT/tests/fixtures"
export R_LIBS="$LIB"
R CMD INSTALL --no-docs --library="$LIB" "$BUILD/r"
(cd "$BUILD/r/tests" && Rscript testthat.R)
