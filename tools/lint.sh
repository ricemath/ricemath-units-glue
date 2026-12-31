#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin" "$HOME/.local/go/bin" "$HOME/go/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$PATH:$JS_TOOLS/node_modules/.bin"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath GOMAXPROCS=2
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi perl wasm go ada r java csharp fortran cobol matlab excel excel-xll php kotlin swift vb sheets"

# The files with a change: commits unique to this branch and its task branch, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: include new sources as well as tracked files
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

fail() { printf '%s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }

lint_capi() {
    C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
    if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
    else
      W="-Wall -Wextra -Wpedantic -Werror"
      for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
      for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
      clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
      cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
    fi
    for h in $(files capi 'include/*.h'); do
        echo "#include \"$h\"" | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c -
        echo "#include \"$h\"" | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c++ -
    done
}

lint_wasm() {
    JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
    if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
    for f in $JS_FILES; do node --check "$f"; done
    if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
}

lint_go() {
    out=$(gofmt -l go)
    [ -z "$out" ] || fail "$out"
    (cd go && go vet ./...)
    for tool in gofumpt goimports; do
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    done
    (cd go && staticcheck ./...)
    (cd go && golangci-lint run ./...)
}

lint_ada() {
    ada_obj="$PWD/target/ada/lint"
    mkdir -p "$ada_obj"
    gnatformat --check -P ada/ricemath_units_glue.gpr "-XRICEMATH_ADA_OBJ=$ada_obj"
    gnatcheck -P ada/ricemath_units_glue.gpr "-XRICEMATH_ADA_OBJ=$ada_obj" -rules -from="$PWD/ada/gnatcheck.rules"
}

lint_perl() {
    perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
    for f in $perl_files; do
      perl -Iperl/lib -c "$f"
    done
    for f in $(find perl -type f -name '*.pm' | sort); do
      out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
      case "$out" in *WARNING*|*ERROR*) printf '%s\n' "$out"; exit 1 ;; esac
    done
    for f in $perl_files; do
      perlcritic --profile perl/.perlcriticrc --severity 3 "$f"
    done
    bad=$(grep -rnE '##[[:space:]]*no critic' perl 2>/dev/null | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]' || true)
    if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
    for f in $perl_files; do
      perltidy --profile=perl/.perltidyrc -st "$f" > "$OUT/tidy"
      diff -u "$f" "$OUT/tidy"
    done
}

lint_matlab() {
    bad=$(grep -RnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style[[:space:]]+--[[:space:]]+[^[:space:]]|pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);' || true)
    if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
    for tool in mh_style mh_lint mh_metric; do
      if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab; else "$tool" matlab; fi
    done
    M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
    M_SYS=$(mkoctfile -p OCTINCLUDEDIR)
    M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
    gcc -std=c99 $M_WARN -fanalyzer $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_WARN $M_INC -isystem "$M_SYS"
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC --suppress=missingIncludeSystem matlab/src/mex_core.c
}

lint_excel() {
    tsc -p excel/tsconfig.json --noEmit
    [ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required tool @types/node is not installed"
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
    bad=$(grep -RnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+(, [@A-Za-z0-9_/-]+)* -- [^[:space:]].*$' || true)
    if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
    require_tool eslint
    require_tool prettier
    [ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required tool typescript-eslint is not installed"
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
    prettier --config excel/package.json --check excel
}

lint_excel_xll() {
    XLL_CC=x86_64-w64-mingw32-gcc
    XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
    XLL_SYS=$($XLL_CC -print-sysroot)
    XLL_SYS=${XLL_SYS:-/usr/x86_64-w64-mingw32}
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- $XLL_FLAGS --target=x86_64-w64-mingw32 -isystem "$XLL_SYS/include"
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src --suppress=missingIncludeSystem excel-xll/src/xll.c excel-xll/tests/harness.c
}

lint_java() {
    javac --release 22 -Xlint:all -Werror -d "$OUT/java" java/src/main/java/com/ricemath/unitsglue/*.java java/src/test/java/com/ricemath/unitsglue/*.java java/examples/Example.java
    javadoc --release 22 -quiet -Xdoclint:all -Werror -d "$OUT/java-doc" java/src/main/java/com/ricemath/unitsglue/*.java
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_fortran() {
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostics" || wait="$wait $f"
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostics" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f"
    done
}

lint_php() {
    for f in $(files php '*.php'); do php -l "$f" >/dev/null; done
}

lint_sheets() {
    for f in $(files sheets "*.js" "*.mjs"); do node --check "$f"; done
}

lint_kotlin() {
    javac --release 22 -Xlint:all -Werror -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/unitsglue/*.java
    kotlinc -Werror -jvm-target 22 -classpath "$OUT/kotlin-java" -d "$OUT/kotlin" kotlin/src/main/kotlin/com/ricemath/unitsglue/kotlin/*.kt kotlin/src/test/kotlin/*.kt kotlin/examples/*.kt
}

lint_swift() {
    swiftc -frontend -parse $(files swift "*.swift")
}

lint_vb() {
    dotnet format whitespace vb --folder --verify-no-changes
}

if [ "${1-}" = --run ]; then
    shift
    case "$1" in
        capi) needed="gcc g++ cc c++ clang-tidy cppcheck" ;;
        wasm) needed="node tsc" ;;
        go) needed="go gofmt gofumpt goimports staticcheck golangci-lint" ;;
        ada) needed="gnatformat gnatcheck" ;;
        r) needed=Rscript ;;
        java) needed="javac javadoc" ;;
        csharp | vb) needed=dotnet ;;
        fortran) needed=gfortran ;;
        cobol) needed=cobc ;;
        perl) needed="perl podchecker perlcritic perltidy" ;;
        matlab) needed="mh_style mh_lint mh_metric mkoctfile gcc clang-tidy cppcheck" ;;
        excel) needed="tsc eslint prettier" ;;
        excel-xll) needed="x86_64-w64-mingw32-gcc clang-tidy cppcheck" ;;
        php) needed=php ;;
        kotlin) needed="javac kotlinc" ;;
        swift) needed=swiftc ;;
        sheets) needed=node ;;
        *) exit 1 ;;
    esac
    for tool in $needed; do require_tool "$tool"; done
    if [ "$1" = excel-xll ]; then lint_excel_xll; else lint_"$1"; fi
    exit
fi

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
mode=${1-}
# Two workers bound CPU use while overlapping independent language checks.
lint_selected() {
    index=0
    for language in $LANGUAGES; do
        slot=$((index % $2))
        index=$((index + 1))
        [ "$slot" -eq "$1" ] || continue
        [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
        if [ "$mode" = --list ]; then echo "$language"; continue; fi
        # A fresh shell with errexit prevents an early finding from being masked by a later success.
        if /bin/sh -e "$0" --run "$language" >"$OUT/$language.txt" 2>&1; then
            :
        else
            cat "$OUT/$language.txt"
            echo "lint: $language has findings"
            touch "$OUT/red"
        fi
        echo "lint: $language is done"
    done
    return 0
}
if [ "$mode" = --list ]; then
    lint_selected 0 1
else
    (lint_selected 0 2) &
    first=$!
    (lint_selected 1 2) &
    second=$!
    wait "$first"
    wait "$second"
fi
test ! -e "$OUT/red"
