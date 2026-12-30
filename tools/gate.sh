#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN". A tool or a Rust target that a step needs and that is missing fails the gate.
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$JS_TOOLS/node_modules/.bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
_gate_path=${BASH_SOURCE[0]:-$0}
cd "${_gate_path%/*}/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed 2>/dev/null) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required tool rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required tool clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "shared number crate: the checked copy matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "workflow actions are pinned by full commit hash"
pin_re='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9._-]+/[A-Za-z0-9._-]+(/[^@[:space:]]+)?@[0-9a-f]{40}[[:space:]]+#[[:space:]]+[^[:space:]]'
uses_re='^[[:space:]]*(-[[:space:]]+)?uses:'
shopt -s nullglob
for wf in .github/workflows/*.yml; do
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ $uses_re ]] && ! [[ "$line" =~ $pin_re ]]; then
      fail "$wf: uses line is not pinned by a full commit hash: $line"
    fi
  done < "$wf"
done
shopt -u nullglob

step "npm workflow: publish only on tag npm-v*, environment npm, dry run on manual run, pinned actions"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "workflow runners: no retired macOS runner (macos-13, macos-14)"
if grep -nE 'macos-1[34]([^0-9]|$)' .github/workflows/*.yml; then
  fail "a workflow names a retired macOS runner (macos-13 or macos-14): use macos-15-intel or macos-15"
fi

step "publish workflow: py-v* trigger, publish job, trusted publishing, version check"
python3 -I - <<'PY_PUBLISH'
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("publish workflow: " + message)


text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
require(re.search(r'^    tags: \["py-v\*"\]$', text, re.MULTILINE) is not None, "trigger must be tags py-v*")
require('"v*"' not in text, "a v* tag trigger must not start this workflow")
require(re.search(r"^  workflow_dispatch:$", text, re.MULTILINE) is not None, "workflow_dispatch trigger is missing")
jobs_text = text[text.index("\njobs:\n"):]
parts = re.split(r"^  (\w[\w-]*):\s*$", jobs_text, flags=re.MULTILINE)
jobs = dict(zip(parts[1::2], parts[2::2]))
require("wheels" in jobs and "publish" in jobs, "jobs wheels and publish are required")
publish = jobs["publish"]
require(re.search(r"^    needs: wheels$", publish, re.MULTILINE) is not None, "publish must need the build job wheels")
require("startsWith(github.ref, 'refs/tags/py-v')" in publish, "publish must run only for refs/tags/py-v")
require(re.search(r"^      name: pypi$", publish, re.MULTILINE) is not None, "publish environment must be pypi")
require("url: https://pypi.org/p/pyrmathunitsglue" in publish, "publish environment url must name pyrmathunitsglue")
require(len(re.findall(r"id-token: write", text)) == 1 and "id-token: write" in publish, "id-token: write only in publish")
require("pyproject.toml" in publish and "GITHUB_REF_NAME#py-v" in publish, "publish needs the version check against the tag")
require("pypa/gh-action-pypi-publish@" in publish and "packages-dir: dist" in publish, "publish must use pypa/gh-action-pypi-publish")
print("publish workflow: trigger, publish job, trusted publishing and version check present")
PY_PUBLISH

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("release files: " + message)


cff = Path("CITATION.cff").read_text(encoding="utf-8")
# These seed metadata fields use one scalar per line, with JSON double quotes or bare text.
def scalar(name):
    values = re.findall(r"^" + re.escape(name) + r": *(.+?) *$", cff, re.MULTILINE)
    require(len(values) == 1, "CITATION.cff needs one " + name)
    value = values[0]
    return json.loads(value) if value.startswith('"') else value


require(scalar("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = scalar("title")
require(isinstance(title, str) and bool(title.strip()), "CITATION.cff needs a title")
require(scalar("license") == "MIT OR Apache-2.0", "CITATION.cff license differs")
for name, value in re.findall(r'^\s*(?:-\s+)?(orcid|doi|date-released):([^\n]*)$', cff, re.MULTILINE):
    require(value.strip() == '""', "CITATION.cff " + name + " must be absent or empty double quotes")

zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title differs from CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license differs")
for name in ("doi", "publication_date"):
    require(zenodo.get(name) == "", ".zenodo.json " + name + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

# Paths outside src/, benches/, tests/ and examples/ that the Cargo.toml include list adds for a test or build.
EXTRA = ()
ALLOWED = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff", *EXTRA,
}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    raise SystemExit("crates.io package: " + message)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"], capture_output=True, text=True, check=False
)
if run.returncode != 0:
    fail("cargo package --list failed (exit " + str(run.returncode) + "): " + run.stderr.strip())
listed = [line for line in run.stdout.splitlines() if line]
for path in listed:
    if path not in ALLOWED and not path.startswith(("src/", "benches/", "tests/", "examples/")):
        fail("path not allowed in the package: " + path)
for path in REQUIRED:
    if path not in listed:
        fail("required path missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in listed:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail("archive is " + str(size) + " bytes, more than " + str(LIMIT))
print("crates.io package: " + str(len(listed)) + " files, archive " + str(size) + " bytes")
PY_PACKAGE

step "crates.io package: unpack and run its tests with no python3, node or git"
pkg_tmp="$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="pkg-test-"))')"
[ -n "$pkg_tmp" ] && [ -d "$pkg_tmp" ] || fail "could not make a temporary folder for the package test"
pkg_bin="$pkg_tmp/bin"
mkdir -p "$pkg_bin" "$pkg_tmp/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
    tool_path="$(command -v "$tool" || true)"
    if [ -n "$tool_path" ]; then ln -s "$tool_path" "$pkg_bin/$tool"; fi
done
for tool in python3 node git; do
    printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_bin/$tool"
    chmod +x "$pkg_bin/$tool"
done
# ricemath-core 0.1.3 is not on the registry yet: the checked copy stands in for it (config only, not in the package).
pkg_patch="patch.crates-io.ricemath-core.path=\"$PWD/vendor/generated/num-core\""
cargo package --no-verify --allow-dirty --offline --config "$pkg_patch" > "$pkg_tmp/package.log" 2>&1 || { cat "$pkg_tmp/package.log"; python3 -I -c 'import shutil,sys; shutil.rmtree(sys.argv[1], True)' "$pkg_tmp"; fail "cargo package failed"; }
python3 -I - "$pkg_tmp" <<'PY_UNPACK' || { python3 -I -c 'import shutil,sys; shutil.rmtree(sys.argv[1], True)' "$pkg_tmp"; fail "could not unpack the crate package"; }
import sys
import tarfile
from pathlib import Path

crates = sorted(Path("target/package").glob("ricemath-units-glue-*.crate"))
if len(crates) != 1:
    raise SystemExit("expected exactly one .crate file, found " + str(len(crates)))
with tarfile.open(crates[0]) as tar:
    tar.extractall(Path(sys.argv[1]) / "unpacked", filter="data")
PY_UNPACK
repo_root="$PWD"
# Tests bake in CARGO_MANIFEST_DIR; a build kept from an earlier unpack folder would read a deleted path.
python3 -I -c 'import shutil,sys; shutil.rmtree(sys.argv[1], True)' "$repo_root/target/package-test"
pkg_status=0
(
    cd "$pkg_tmp"/unpacked/ricemath-units-glue-*
    PATH="$pkg_bin" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" CARGO_TARGET_DIR="$repo_root/target/package-test" \
        "$(command -v cargo)" test --offline --config "$pkg_patch" > "$pkg_tmp/test.log" 2>&1
) || pkg_status=$?
if [ "$pkg_status" -ne 0 ]; then cat "$pkg_tmp/test.log"; fi
pkg_total="$(python3 -I - "$pkg_tmp/test.log" <<'PY_SUM'
import re
import sys

total = 0
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    found = re.match(r"test result: ok\. (\d+) passed", line)
    if found:
        total += int(found.group(1))
print(total)
PY_SUM
)"
python3 -I -c 'import shutil,sys; shutil.rmtree(sys.argv[1], True)' "$pkg_tmp"
echo "crates.io package: $pkg_total tests passed in the unpacked package"
[ "$pkg_status" -eq 0 ] || fail "tests of the unpacked package failed"
[ "$pkg_total" -gt 0 ] || fail "no test ran in the unpacked package"

step "python/pyproject.toml version equals the root Cargo.toml version (standard-library check)"
python3 -I tools/check_python_version.py

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "NOTICE: the licence texts of the compiled-in crates are current (standard-library check)"
python3 -I tools/third_party_notices.py --check

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bulk table: citations and coverage (standard-library check)"
python3 -I tools/check_bulk.py

step "bibliography register: entries, methods and generated files (standard-library check)"
python3 -I tools/bibliography.py --check

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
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
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "Measured rows: the Rust results that Go, Ada, Fortran, C# and Java replay"
mkdir -p target/measured
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example measured_results > target/measured/measured_results.tsv
RICEMATH_UNITS_GLUE_MEASURED="$PWD/target/measured/measured_results.tsv"
export RICEMATH_UNITS_GLUE_MEASURED

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/${copy##*/}"
  cmp -s "$copy" "$original" || fail "$copy differs from $original"
done
(cd go && go build ./... && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  os=${pair%/*}; arch=${pair#*/}
  (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
  if [ "$pair" = linux/s390x ]; then
    (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
  fi
done
step "Go: the module alone (a copy of go/ outside the repository)"
alone=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$alone"
(
  cd "$alone/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/units-glue
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$alone"

# Ada (ada/): each step prints one SKIPPED line when its tool is missing. Build files go to target/ada.
ada_obj="$PWD/target/ada"
ada_skip() { printf 'SKIPPED: %s\n' "$1"; }
# AUnit is found through the GNAT project path; the system folder holds its project file.
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
# gnatcheck is installed in a folder that is not on the default PATH; put it first when it exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -q -P ada/ricemath_units_glue.gpr "-XRICEMATH_ADA_OBJ=$ada_obj"
else ada_skip gprbuild; fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_units_glue.gpr "-XRICEMATH_ADA_OBJ=$ada_obj"
else ada_skip gnatformat; fi
step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a failure; its findings are in gnatcheck.out in the object folder.
  # Remove an old file first, so that an old run cannot print as a new finding.
  gnatcheck_out="$ada_obj/lib/gnatcheck.out"
  gnatcheck_console="$(mktemp)"
  rm -f "$gnatcheck_out"
  if ! gnatcheck -q -P ada/ricemath_units_glue.gpr "-XRICEMATH_ADA_OBJ=$ada_obj" -rules -from="$PWD/ada/gnatcheck.rules" >"$gnatcheck_console" 2>&1; then
    findings=$(grep -E '^[^[:space:]]+\.(ads|adb):[0-9]+:[0-9]+:' "$gnatcheck_out" 2>/dev/null || true)
    if [ -n "$findings" ]; then
      printf 'gnatcheck findings (file:line:column: rule), from %s:\n%s\n' "$gnatcheck_out" "$findings"
    else
      printf 'gnatcheck failed, and no finding line was found in %s\n' "$gnatcheck_out"
      printf 'gnatcheck output:\n'
      cat "$gnatcheck_console"
    fi
    rm -f "$gnatcheck_console"
    fail "gnatcheck found rule violations (see the lines above)"
  fi
  rm -f "$gnatcheck_console"
else ada_skip gnatcheck; fi
step "Ada: gnatprove level 2 (silver) on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_units_glue.gpr "-XRICEMATH_ADA_OBJ=$ada_obj" --level=2 --report=fail -j2
else ada_skip gnatprove; fi
step "Ada: AUnit tests for Float and Long_Float"
# Only the tool check may skip. A broken test project or source must fail here, with the compiler message.
if command -v gprbuild >/dev/null 2>&1; then
  gprls -P aunit >/dev/null 2>&1 || fail "AUnit is not installed or not on GPR_PROJECT_PATH (gprls -P aunit failed); the Ada tests cannot run"
  gprbuild -q -P ada/tests/ricemath_units_glue_tests.gpr "-XRICEMATH_ADA_OBJ=$ada_obj"
  "$ada_obj/tests/test_runner"
else ada_skip "gprbuild with AUnit"; fi

step "Fortran: build and test the iso_c_binding package (fortran/)"
require_tool gfortran
require_tool fpm
fortran_lib="$PWD/target/release"
cargo build --offline --locked $J --quiet --release -p ricemath-units-glue-capi
(cd fortran && fpm test --flag "-Wall -Wextra -Werror" --link-flag "-L$fortran_lib -Wl,-rpath,$fortran_lib" \
  && fpm run --example example --flag "-Wall -Wextra -Werror" --link-flag "-L$fortran_lib -Wl,-rpath,$fortran_lib")

step "Perl: perl -c and podchecker (perl/)"
perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
for f in $perl_files; do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  case "$out" in *WARNING*|*ERROR*) printf '%s\n' "$out"; exit 1 ;; esac
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $perl_files; do
  perlcritic --profile perl/.perlcriticrc --severity 3 "$f"
done
bad=$(grep -rnE '##[[:space:]]*no critic' perl 2>/dev/null | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
step "Perl: perltidy -st shows no change"
for f in $perl_files; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example measured_results > target/perl/measured_results.tsv
RICEMATH_MEASURED="$PWD/target/perl/measured_results.tsv" prove -I perl/lib perl/t/[01]*.t perl/t/20-docs.t
step "Perl: standalone CPAN tarball, metadata, distcheck and unpacked make test"
prove -I perl/lib perl/t/21-dist.t

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-units-glue-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
grep -hv '^/\*' capi/include/ricemath_unitsglue.h capi/include/ricemath_unitsglue_uncertain.h | grep -oE 'rm_unitsglue_[a-z0-9_]+\(' | tr -d '(' | sort > target/capi/declared.txt
nm -D --defined-only target/release/libricemath_units_glue_capi.so | awk '$3 ~ /^rm_unitsglue_/ { print $3 }' | sort > target/capi/exported.txt
diff -u target/capi/declared.txt target/capi/exported.txt

step "LibreOffice: generated files are current"
python3 -I tools/gen_libreoffice.py --check

step "LibreOffice: files, fixture replay, two equal builds, Calc test (skipped when soffice is missing)"
python3 -I libreoffice/tests/files_check.py
python3 -I libreoffice/tests/replay.py target/release/libricemath_units_glue_capi.so
mkdir -p target/lo
python3 -I tools/build_oxt.py target/lo/a.oxt --lib linux-x86_64=target/release/libricemath_units_glue_capi.so
python3 -I tools/build_oxt.py target/lo/b.oxt --lib linux-x86_64=target/release/libricemath_units_glue_capi.so
cmp target/lo/a.oxt target/lo/b.oxt
python3 -I libreoffice/tests/soffice_test.py target/lo/a.oxt target/release/libricemath_units_glue_capi.so

step "C library: header is valid C99 and C++11"
echo '#include "capi/include/ricemath_unitsglue.h"' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c -
echo '#include "capi/include/ricemath_unitsglue.h"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I . -x c++ -

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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

step "COBOL: GnuCOBOL 3 or later, example of cobol/README.md and cobol/tests (static C library)"
cobc_major=$(cobc --version | sed -n '1s/.*) *\([0-9][0-9]*\)\..*/\1/p')
[ -n "$cobc_major" ] && [ "$cobc_major" -ge 3 ] || fail "required tool cobc must be GnuCOBOL 3 or later"
mkdir -p target/cobol
COBC="cobc -x -free -fstatic-call -Wall -I cobol/copy"
CLIB="target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm"
$COBC -o target/cobol/example cobol/examples/example.cob $CLIB
target/cobol/example > target/cobol/example-actual.txt
awk '
  $0 == "<!-- expected output of cobol/examples/example.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > target/cobol/example-expected.txt
test -s target/cobol/example-expected.txt
diff -u target/cobol/example-expected.txt target/cobol/example-actual.txt
for t in cobol/tests/*.cob; do
  name=${t##*/}; name=${name%.cob}
  $COBC -o "target/cobol/$name" "$t" $CLIB
  "target/cobol/$name"
done

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-units-glue-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm target/wasm/units-glue.wasm
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node wasm/tests/bulk.mjs target/wasm/units-glue.wasm
node wasm/tests/table.mjs target/wasm/units-glue.wasm
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example measured_results > target/wasm/measured_results.tsv
node wasm/tests/measured.mjs target/wasm/units-glue.wasm target/wasm/measured_results.tsv
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/units-glue.wasm > target/wasm/example-actual.txt
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt

step "Google Sheets: one script file from the WebAssembly module, built twice and tested in a bare context"
mkdir -p target/sheets
node sheets/build.mjs target/wasm/units-glue.wasm target/sheets/units-glue-sheets.js
node --test sheets/tests/sheets.mjs

step "C#: required dotnet tool, offline restore, warning-free build, format check, replay and thread tests"
require_tool dotnet
cargo build --offline --locked $J --release -p ricemath-units-glue-capi
mkdir -p target/csharp
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/csharp/fixture_results.tsv
dotnet restore csharp/tests/RiceMath.UnitsGlue.Tests.csproj --artifacts-path target/csharp
dotnet build csharp/tests/RiceMath.UnitsGlue.Tests.csproj --no-restore --artifacts-path target/csharp -warnaserror
dotnet format csharp/tests/RiceMath.UnitsGlue.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.UnitsGlue.csproj --verify-no-changes --no-restore
CSHARP_NATIVE="$PWD/target/release/libricemath_units_glue_capi.so"
RICEMATH_UNITS_GLUE_LIB="$CSHARP_NATIVE" dotnet target/csharp/bin/RiceMath.UnitsGlue.Tests/debug/RiceMath.UnitsGlue.Tests.dll target/csharp/fixture_results.tsv "$PWD"
test "$(git ls-files csharp | grep -c -E '(^|/)(obj|bin)/' || true)" = 0

step "C#: dotnet pack for this platform, version check, replay against the package only"
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
test -n "$CS_VERSION"
grep -q "<Version>$CS_VERSION</Version>" csharp/src/RiceMath.UnitsGlue.csproj || fail "csharp package version differs from Cargo.toml ($CS_VERSION)"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) CS_RID=linux-x64 ;;
  Linux-aarch64 | Linux-arm64) CS_RID=linux-arm64 ;;
  Darwin-x86_64) CS_RID=osx-x64 ;;
  Darwin-arm64) CS_RID=osx-arm64 ;;
  *) fail "no C# runtime identifier for this platform" ;;
esac
rm -rf target/csharp-native target/csharp-pkg target/csharp-pkg-test
mkdir -p "target/csharp-native/runtimes/$CS_RID/native" target/csharp-pkg
cp "$CSHARP_NATIVE" "target/csharp-native/runtimes/$CS_RID/native/"
dotnet pack csharp/src/RiceMath.UnitsGlue.csproj --artifacts-path target/csharp-pack -p:NativeRuntimes="$PWD/target/csharp-native" -o target/csharp-pkg
test -s "target/csharp-pkg/RiceMath.UnitsGlue.$CS_VERSION.nupkg"
python3 -I - "target/csharp-pkg/RiceMath.UnitsGlue.$CS_VERSION.nupkg" "$CS_RID" "$CS_VERSION" <<'PY'
import sys, zipfile
names, rid, version = zipfile.ZipFile(sys.argv[1]).namelist(), sys.argv[2], sys.argv[3]
spec = zipfile.ZipFile(sys.argv[1]).read("RiceMath.UnitsGlue.nuspec").decode()
for need in ("<license type=\"expression\">MIT OR Apache-2.0</license>", "<readme>README.md</readme>", "<repository ", f"<version>{version}</version>", "<projectUrl>https://ricemath.com/</projectUrl>"):
    assert need in spec, need
assert "<dependency " not in spec, "package has a dependency"
assert any(n.startswith(f"runtimes/{rid}/native/") for n in names), names
assert "README.md" in names and any(n.endswith("RiceMath.UnitsGlue.xml") for n in names), names
PY
dotnet restore csharp/tests/RiceMath.UnitsGlue.Tests.csproj --artifacts-path target/csharp-pkg-test --packages target/csharp-pkg-test/packages --source "$PWD/target/csharp-pkg" -p:ReplayPackageVersion="$CS_VERSION"
dotnet build csharp/tests/RiceMath.UnitsGlue.Tests.csproj --no-restore --artifacts-path target/csharp-pkg-test -warnaserror -p:ReplayPackageVersion="$CS_VERSION"
env -u RICEMATH_UNITS_GLUE_LIB dotnet target/csharp-pkg-test/bin/RiceMath.UnitsGlue.Tests/debug/RiceMath.UnitsGlue.Tests.dll target/csharp/fixture_results.tsv "$PWD"
bash csharp/pack.sh
test "$(git ls-files csharp | grep -c -E '(^|/)(obj|bin)/' || true)" = 0

step "Java: required JDK tools, release 22 compilation, native replay and warning-free documentation"
require_tool javac
require_tool java
require_tool javadoc
mkdir -p target/java target/java-doc
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/unitsglue/*.java java/src/test/java/com/ricemath/unitsglue/*.java java/examples/Example.java
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/java/fixture_results.tsv
JAVA_NATIVE="$PWD/target/release/libricemath_units_glue_capi.so"
java --enable-native-access=ALL-UNNAMED -Dricemath.units-glue.lib="$JAVA_NATIVE" -cp target/java com.ricemath.unitsglue.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.units-glue.lib="$JAVA_NATIVE" -cp target/java com.ricemath.unitsglue.ReplayTest target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.units-glue.lib="$JAVA_NATIVE" -cp target/java com.ricemath.unitsglue.MeasuredTest "$RICEMATH_UNITS_GLUE_MEASURED"
java --enable-native-access=ALL-UNNAMED -Dricemath.units-glue.lib="$JAVA_NATIVE" -cp target/java com.ricemath.unitsglue.LoaderTest
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/unitsglue/*.java

step "Java jar: library for this platform inside the jar, replay from the jar with no library property and no library path"
require_tool jar
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) JAR_PLATFORM=linux-x86_64; JAR_LIB=libricemath_units_glue_capi.so ;;
  Linux-aarch64) JAR_PLATFORM=linux-aarch64; JAR_LIB=libricemath_units_glue_capi.so ;;
  Darwin-x86_64) JAR_PLATFORM=macos-x86_64; JAR_LIB=libricemath_units_glue_capi.dylib ;;
  Darwin-arm64) JAR_PLATFORM=macos-aarch64; JAR_LIB=libricemath_units_glue_capi.dylib ;;
  *) fail "Java jar step: unsupported gate platform $(uname -s)-$(uname -m)" ;;
esac
rm -rf target/java-jar
mkdir -p target/java-jar/classes "target/java-jar/classes/native/$JAR_PLATFORM" target/java-jar/test
javac --release 22 -Xlint:all -Werror -d target/java-jar/classes java/src/main/java/com/ricemath/unitsglue/*.java
cp "target/release/$JAR_LIB" "target/java-jar/classes/native/$JAR_PLATFORM/$JAR_LIB"
jar --create --file target/java-jar/ricemath-units-glue.jar -C target/java-jar/classes .
jar --list --file target/java-jar/ricemath-units-glue.jar | grep -qx "native/$JAR_PLATFORM/$JAR_LIB"
javac --release 22 -Xlint:all -Werror -cp target/java-jar/ricemath-units-glue.jar -d target/java-jar/test java/src/test/java/com/ricemath/unitsglue/BindingTest.java java/src/test/java/com/ricemath/unitsglue/ReplayTest.java
env -u RICEMATH_UNITS_GLUE_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp target/java-jar/test:target/java-jar/ricemath-units-glue.jar com.ricemath.unitsglue.BindingTest
env -u RICEMATH_UNITS_GLUE_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp target/java-jar/test:target/java-jar/ricemath-units-glue.jar com.ricemath.unitsglue.ReplayTest target/java/fixture_results.tsv

step "Java: pom.xml is well formed with the Maven Central fields and the Cargo.toml version; maven.yml publishes only on a v* tag with pinned actions"
python3 -I - <<'PY_POM'
import re
import xml.etree.ElementTree as ET
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("java pom/maven workflow: " + message)


ns = "{http://maven.apache.org/POM/4.0.0}"
root = ET.parse("java/pom.xml").getroot()


def text(path):
    node = root.find("/".join(ns + part for part in path.split("/")))
    return (node.text or "").strip() if node is not None else ""


cargo = re.search(r'^version = "([^"]+)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
require(text("groupId") == "com.ricemath", "groupId")
require(text("artifactId") == "ricemath-units-glue", "artifactId")
require(text("version") == cargo, "pom version differs from Cargo.toml")
for field in ("name", "description", "url", "scm/url", "scm/connection", "developers/developer/name"):
    require(text(field), "missing " + field)
require(text("url") == "https://ricemath.com", "url")
licences = [n.text for n in root.findall(f"{ns}licenses/{ns}license/{ns}name")]
require(len(licences) == 2 and any("MIT" in x for x in licences) and any("Apache" in x for x in licences), "licences")
require(not root.findall(f"{ns}dependencies"), "pom must have no dependency")
pom_text = Path("java/pom.xml").read_text(encoding="utf-8")
require("maven-source-plugin" in pom_text and "maven-javadoc-plugin" in pom_text, "source and javadoc jars")

workflow = Path(".github/workflows/maven.yml").read_text(encoding="utf-8")
require("tags: ['v*']" in workflow, "trigger must be the v* tag")
require(workflow.count("environment: maven-central") == 1, "environment maven-central")
require("startsWith(github.ref, 'refs/tags/v')" in workflow, "publish must need a v* tag")
for number, line in enumerate(workflow.splitlines(), 1):
    match = re.match(r"^\s*(?:-\s+)?uses:\s*(\S+)", line)
    if match:
        require(re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", match.group(1)), f"maven.yml:{number}: action not pinned to a full commit")
        require(not match.group(1).startswith("ricemath/"), f"maven.yml:{number}: uses another repository workflow")
PY_POM

step "Kotlin: required tool kotlinc, strict compilation, coverage, replay, errors and page tests"
bash tools/kotlin_gate.sh

step "Swift: required tool swift, XCTest coverage, replay, errors and threads, example and page"
bash tools/swift_gate.sh

step "Visual Basic: required dotnet tool, offline restore, warning-free build, tests and example, page"
bash tools/vb_gate.sh

step "PHP: required tool php 8.2 with ffi, generated declarations, php -l, coverage, replay, errors, loader and page tests"
bash tools/php_gate.sh

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/python/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example measured_results > target/python/measured_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITS_GLUE_LIB="$PWD/target/release/libricemath_units_glue_capi.so" RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_UNITS_GLUE_MEASURED="$PWD/target/python/measured_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "notebook: generator is reproducible and the stored outputs agree with the package"
PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITS_GLUE_LIB="$PWD/target/release/libricemath_units_glue_capi.so" python3 -I tools/gen_notebook.py --check
PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITS_GLUE_LIB="$PWD/target/release/libricemath_units_glue_capi.so" python3 -I tools/check_notebook.py
step "Python pyo3: fmt, clippy, build and tests (python/pyo3, its own Cargo.lock)"
pyo3_cargo=(--manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3)
root_metadata=$(cargo metadata --offline --no-deps --format-version 1)
if [[ "$root_metadata" == *'"name":"pyrmathunitsglue-pyo3"'* ]]; then
  fail "python/pyo3 is a member of the root workspace"
fi
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --release "${pyo3_cargo[@]}" --all-targets -- -D warnings
cargo build --offline --locked $J --release "${pyo3_cargo[@]}"
rm -rf target/pyo3-site
mkdir -p target/pyo3-site
cp -R python/pyrmathunitsglue target/pyo3-site/
cp target/pyo3/release/lib_native_pyo3.so target/pyo3-site/pyrmathunitsglue/_native_pyo3.abi3.so
PYTHONPATH=target/pyo3-site PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITS_GLUE_LIB="$PWD/target/release/libricemath_units_glue_capi.so" python3 -m pytest -q -p no:cacheprovider --ignore=python/pyo3/tests/wheel python/pyo3/tests

step "Python: wheel build (maturin, pyo3), install and replay"
require_tool maturin
rm -rf target/wheels target/wheel-venv target/wheel-run
gate_root="$PWD"
bash tools/python/stage_licences.sh
(cd python && CARGO_TARGET_DIR="$gate_root/target/pyo3" maturin build --release --offline --locked --out "$gate_root/target/wheels")
python3 -I tools/python/check_wheel_licences.py "$gate_root/target/wheels"
rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
shopt -s nullglob
wheels=(target/wheels/*.whl)
shopt -u nullglob
[ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one wheel in target/wheels, found ${#wheels[@]}"
wheel_file="$gate_root/${wheels[0]}"
case "$(basename "$wheel_file")" in
  pyrmathunitsglue-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "unexpected wheel name (expected an abi3 wheel): $wheel_file" ;;
esac
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$wheel_file"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  unset RICEMATH_UNITS_GLUE_LIB PYTHONPATH
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITS_GLUE_WHEEL="$wheel_file" \
    RICEMATH_UNITS_GLUE_RESULTS="$gate_root/target/python/fixture_results.tsv" \
    "$gate_root/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
    "$gate_root/python/pyo3/tests/wheel" "$gate_root/python/tests/test_replay.py" "$gate_root/python/tests/test_threads_four.py"
)

step "Licence files: the npm package and the C archive carry NOTICE (standard-library check)"
python3 -I - <<'PY_COPIES'
import json
from pathlib import Path
root = Path(".")
npm = json.loads((root / "wasm/js/package.json").read_text(encoding="utf-8"))["files"]
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    assert name in npm, f"wasm/js/package.json files lacks {name}"
for script in ("wasm/build-npm.sh", ".github/workflows/c-release.yml"):
    text = (root / script).read_text(encoding="utf-8")
    assert "NOTICE" in text, f"{script} does not copy NOTICE"
PY_COPIES

step "Python: keep.rs matches the C header, free-threaded check, source package"
python3 -I tools/gen_keep.py --check
cargo check --offline --locked $J "${pyo3_cargo[@]}" --no-default-features --features free-threaded
rm -rf target/sdist-out
(cd python && maturin sdist --out "$gate_root/target/sdist-out")
python3 -I - target/sdist-out <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
for banned in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    hits = [n for n in names if n.endswith(banned)]
    if hits:
        raise SystemExit(f"source package holds a built file: {hits}")
for needed in ("Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs", "capi/src/lib.rs",
               "capi/Cargo.toml", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
               "python/pyo3/src/keep.rs"):
    if needed not in names:
        raise SystemExit(f"source package lacks {needed}")
print(f"source package: {len(names)} files, no built library")
PY_SDIST
bash tools/python/sdist_install_check.sh target/sdist-out "$gate_root/target/python/fixture_results.tsv"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(grep -RnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style[[:space:]]+--[[:space:]]+[^[:space:]]|pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab; else "$tool" matlab; fi
done
step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
M_SYS=$(mkoctfile -p OCTINCLUDEDIR)
M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
gcc -std=c99 $M_WARN -fanalyzer $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_WARN $M_INC -isystem "$M_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC --suppress=missingIncludeSystem matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-units-glue-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_unitsglue_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/matlab/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example measured_results > target/matlab/measured_results.tsv
RICEMATH_UNITS_GLUE_MEASURED="$PWD/target/matlab/measured_results.tsv" RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'tests')); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required tool @types/node is not installed"
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
bad=$(grep -RnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+(, [@A-Za-z0-9_/-]+)* -- [^[:space:]].*$' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required tool typescript-eslint is not installed"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi
step "Excel: custom functions under Node over the wasm module"
cp target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm target/wasm/ricemath_units_glue_wasm.wasm
RICEMATH_UNITS_GLUE_WASM="$PWD/target/wasm/ricemath_units_glue_wasm.wasm" RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
xll_start=$SECONDS
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-units-glue-capi
printf 'XLL static library: %ss\n' "$((SECONDS - xll_start))"
step "XLL: cross build with -Werror"
xll_start=$SECONDS
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-units-glue-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_units_glue_capi.a"
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_unitsglue.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
printf 'XLL cross build: %ss\n' "$((SECONDS - xll_start))"
step "XLL: clang-tidy and cppcheck"
xll_start=$SECONDS
XLL_SYS=$($XLL_CC -print-sysroot)
XLL_SYS=${XLL_SYS:-/usr/x86_64-w64-mingw32}
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- $XLL_FLAGS --target=x86_64-w64-mingw32 -isystem "$XLL_SYS/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src --suppress=missingIncludeSystem excel-xll/src/xll.c excel-xll/tests/harness.c
printf 'XLL lint: %ss\n' "$((SECONDS - xll_start))"
step "XLL: UDF harness under wine"
xll_start=$SECONDS
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_unitsglue.xll target/xll/fixture_results.tsv tests/fixtures "$PWD/target/measured/measured_results.tsv"
printf 'XLL harness: %ss\n' "$((SECONDS - xll_start))"
step "R: build and install the package, run testthat (r/)"
require_tool Rscript
require_tool R
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' || fail "required R package testthat is not installed"
cargo build --offline --locked $J --quiet --release -p ricemath-units-glue-capi
r_work=$(mktemp -d "${TMPDIR:-/tmp}/rpkg.XXXXXX")
mkdir -p "$r_work/lib" "$r_work/src"
cp -R r/. "$r_work/src/"
RICEMATH_CAPI_INCLUDE="$PWD/capi/include" RICEMATH_CAPI_LIB="$PWD/target/release" R CMD INSTALL --no-docs -l "$r_work/lib" "$r_work/src" > "$r_work/install.log" 2>&1 || { cat "$r_work/install.log"; fail "R package build failed"; }
cargo run --offline --locked $J --quiet -p ricemath-units-glue-wasm --example measured_results > "$r_work/measured_results.tsv"
(cd r/tests && RICEMATH_MEASURED="$r_work/measured_results.tsv" RICEMATH_FIXTURES="$PWD/../../tests/fixtures" R_LIBS="$r_work/lib" Rscript -e 'library(testthat); library(ricemathunitsglue); test_dir("testthat", reporter = "summary", stop_on_failure = TRUE)')
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: functions.md and every page with the user-page line (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
