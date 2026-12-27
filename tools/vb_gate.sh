#!/usr/bin/env bash
# Gate step "Visual Basic": check the tool, build with an empty package source, run the tests and the
# example, compare the page. Run from the repository root, after the C# steps; needs the Java replay file.
set -euo pipefail

command -v dotnet >/dev/null 2>&1 || { echo "ERROR: required tool dotnet is not installed"; exit 1; }

LIB="$PWD/target/release/libricemath_units_glue_capi.so"
[ -f "$LIB" ] || { echo "ERROR: the C library is not built in target/release"; exit 1; }
[ -f target/java/fixture_results.tsv ] || { echo "ERROR: target/java/fixture_results.tsv is absent (Java step first)"; exit 1; }

mkdir -p target/vb/nosrc
for project in vb/tests/RiceMath.UnitsGlue.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" -p:ArtifactsPath="$PWD/target/vb" -p:RestoreSources="$PWD/target/vb/nosrc"
  # Keep both the C# and VB compilers in this process's filesystem sandbox.
  dotnet build "$project" -c Release --no-restore -p:ArtifactsPath="$PWD/target/vb" -p:UseSharedCompilation=false -warnaserror
done

RICEMATH_UNITS_GLUE_LIB="$LIB" dotnet target/vb/bin/RiceMath.UnitsGlue.Vb.Tests/release/RiceMath.UnitsGlue.Vb.Tests.dll target/java/fixture_results.tsv "$PWD"
RICEMATH_UNITS_GLUE_LIB="$LIB" dotnet target/vb/bin/Example/release/Example.dll > target/vb/example-actual.txt

# The page holds the program and its output as the first vb block and the text block after "Output:".
awk '/^```vb$/ { block = 1; next } block && /^```$/ { exit } block { print }' vb/README.md > target/vb/program-expected.txt
awk '$0 == "Output:" { marker = 1; next } marker && $0 == "```text" { block = 1; next } block && $0 == "```" { exit } block { print }' vb/README.md > target/vb/example-expected.txt
test -s target/vb/program-expected.txt
test -s target/vb/example-expected.txt
diff -u target/vb/program-expected.txt vb/example/Program.vb
diff -u target/vb/example-expected.txt target/vb/example-actual.txt
