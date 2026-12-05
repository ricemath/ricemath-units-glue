#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json
cargo test --offline --locked $J --example validation_report

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $*"; return 1; }
}

step "Go: build, vet, standard library only (go/)"
if have_go "build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "formatters"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    os=${pair%/*}; arch=${pair#*/}
    (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
    if [ "$pair" = linux/s390x ]; then
      (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
    fi
  done
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
step "Perl: perl -c and podchecker (perl/)"
perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
for f in $perl_files; do
  perl -Iperl/lib -c "$f"
done
if have podchecker; then
  for f in $(find perl -type f -name '*.pm' | sort); do
    out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
    case "$out" in *WARNING*|*ERROR*) printf '%s\n' "$out"; exit 1 ;; esac
  done
fi
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if have perlcritic && perlcritic --version >/dev/null 2>&1; then
  for f in $perl_files; do
    perlcritic --profile perl/.perlcriticrc --severity 3 "$f"
  done
else
  echo "SKIPPED: perlcritic is not usable"
fi
bad=$(grep -rnE '##[[:space:]]*no critic' perl 2>/dev/null | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
step "Perl: perltidy -st shows no change"
if have perltidy && perltidy --version >/dev/null 2>&1; then
  for f in $perl_files; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
else
  echo "SKIPPED: perltidy is not usable"
fi
step "Perl: tests under prove"
if perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  prove -I perl/lib -r perl/t
else
  echo "SKIPPED: Perl module Test2::V0 is not installed"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-units-glue-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
if have nm; then
  grep -v '^/\*' capi/include/ricemath_unitsglue.h | grep -oE 'rm_unitsglue_[a-z0-9_]+\(' | tr -d '(' | sort > target/capi/declared.txt
  nm -D --defined-only target/release/libricemath_units_glue_capi.so | awk '$3 ~ /^rm_unitsglue_/ { print $3 }' | sort > target/capi/exported.txt
  diff -u target/capi/declared.txt target/capi/exported.txt
fi

step "C library: header is valid C99 and C++11"
if have cc; then
  echo '#include "capi/include/ricemath_unitsglue.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c -
fi
if have c++; then
  echo '#include "capi/include/ricemath_unitsglue.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c++ -
fi

step "C library: C99 smoke test"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm -o target/capi/example-static
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_units_glue_capi -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example-expected.txt
  test -s target/capi/example-expected.txt
  target/capi/example-static > target/capi/example-static.txt
  target/capi/example-shared > target/capi/example-shared.txt
  diff -u target/capi/example-expected.txt target/capi/example-static.txt
  diff -u target/capi/example-expected.txt target/capi/example-shared.txt
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-units-glue-wasm
    mkdir -p target/wasm
    cp target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm target/wasm/units-glue.wasm
    node wasm/tests/check-types.mjs
    cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/wasm/fixture_results.tsv
    node wasm/tests/replay.mjs
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
  fi
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    node wasm/js/example.mjs target/wasm/units-glue.wasm > target/wasm/example-actual.txt
    awk '
      $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
      marker && $0 == "```text" { block = 1; next }
      block && $0 == "```" { exit }
      block { print }
    ' docs/wasm.md > target/wasm/example-expected.txt
    test -s target/wasm/example-expected.txt
    diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
  fi
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITS_GLUE_LIB="$PWD/target/release/libricemath_units_glue_capi.so" RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(grep -RnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style[[:space:]]+--[[:space:]]+[^[:space:]]|pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
for tool in mh_style mh_lint mh_metric; do
  if have "$tool"; then
    if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab; else "$tool" matlab; fi
  fi
done
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  M_SYS=$(mkoctfile -p OCTINCLUDEDIR)
  M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
  if have gcc; then gcc -std=c99 $M_WARN -fanalyzer $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_WARN $M_INC -isystem "$M_SYS"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC --suppress=missingIncludeSystem matlab/src/mex_core.c; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-units-glue-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_unitsglue_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
  else
    echo "SKIPPED: @types/node is not installed"
  fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
bad=$(grep -RnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+(, [@A-Za-z0-9_/-]+)* -- [^[:space:]].*$' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
if have eslint; then
  if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else
    echo "SKIPPED: typescript-eslint is not installed"
  fi
fi
if have prettier; then prettier --config excel/package.json --check excel; fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi
step "Excel: custom functions under Node over the wasm module"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    cp target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm target/wasm/ricemath_units_glue_wasm.wasm
    RICEMATH_UNITS_GLUE_WASM="$PWD/target/wasm/ricemath_units_glue_wasm.wasm" RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
  fi
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  have "$XLL_CC" || return 1
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || {
    echo "SKIPPED: rust target $XLL_TARGET is not installed"; return 1;
  }
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
xll_start=$SECONDS
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-units-glue-capi
fi
printf 'XLL static library: %ss\n' "$((SECONDS - xll_start))"
step "XLL: cross build with -Werror"
xll_start=$SECONDS
if xll_ready; then
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-units-glue-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_units_glue_capi.a"
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_unitsglue.xll
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
printf 'XLL cross build: %ss\n' "$((SECONDS - xll_start))"
step "XLL: clang-tidy and cppcheck"
xll_start=$SECONDS
if xll_ready; then
  XLL_SYS=$($XLL_CC -print-sysroot)
  XLL_SYS=${XLL_SYS:-/usr/x86_64-w64-mingw32}
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- $XLL_FLAGS --target=x86_64-w64-mingw32 -isystem "$XLL_SYS/include"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src --suppress=missingIncludeSystem excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
printf 'XLL lint: %ss\n' "$((SECONDS - xll_start))"
step "XLL: UDF harness under wine"
xll_start=$SECONDS
if xll_ready && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_unitsglue.xll target/xll/fixture_results.tsv tests/fixtures
fi
printf 'XLL harness: %ss\n' "$((SECONDS - xll_start))"
printf '\nGATE GREEN\n'
