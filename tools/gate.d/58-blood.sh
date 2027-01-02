step "Blood: native numbers, check, tests and lint (offline)"
command -v blood >/dev/null 2>&1 || { printf 'MISSING TOOL: blood\n' >&2; exit 1; }
python3 -I tools/blood_rules.py .
# Always start fresh: the folder, the compiler store and earlier test verdicts stay out.
python3 -I - <<'PY_BLOOD'
from pathlib import Path
import shutil

root = Path("target/blood")
if root.exists():
    shutil.rmtree(root)
root.mkdir(parents=True)
shutil.copytree("blood", root / "work", ignore=shutil.ignore_patterns(".blood"))
PY_BLOOD
expected_tests=$(python3 -I tools/blood_rules.py . --count)
(
    cd target/blood/work
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood --version
    nice -n 10 blood check
    nice -n 10 blood test --engine native > ../test.out 2>&1 || { cat ../test.out; exit 1; }
    cat ../test.out
    nice -n 10 blood lint
    nice -n 10 blood build check.main -o ../check-program
    nice -n 10 blood build example.main -o ../example-program
)
python3 -I - "$expected_tests" <<'PY_COUNT'
import re
import sys
from pathlib import Path

want = int(sys.argv[1])
lines = Path("target/blood/test.out").read_text(encoding="utf-8").splitlines()
summary = [x for x in lines if re.search(r"\bpicked=", x)]
found = re.fullmatch(
    r"ok listed=\d+ picked=(\d+) executed=(\d+) passed=(\d+) failed=0 skipped=0 refused=0",
    summary[-1].strip(),
) if summary else None
if want == 0 or not found or {int(g) for g in found.groups()} != {want}:
    raise SystemExit(f"Blood test summary is missing or wrong (want {want}): {summary}")
PY_COUNT

nice -n 10 cargo run --offline --locked --quiet -j 2 --example blood_table > target/blood/table.tsv
nice -n 10 cargo test --offline --locked -j 2 --example blood_table
python3 -I - <<'PY_REPLAY'
from pathlib import Path
import subprocess

root = Path("target/blood")
program = (root / "check-program").resolve()
table = root / "table.tsv"
rows = table.read_text(encoding="utf-8").splitlines()
run = subprocess.run([str(program), str(table.resolve())], capture_output=True, text=True, timeout=60, check=False)
if run.returncode != 0 or run.stdout.strip() != f"compared {len(rows)} lines":
    raise SystemExit(f"Blood replay failed: {run.stdout}{run.stderr}")
print(run.stdout.strip())
# Each variant changes exactly the advertised property of the fresh table.
changed = rows.copy()
index = next(i for i, row in enumerate(rows) if row.startswith("Fraction.to_float\t") and not row.endswith("None"))
changed[index] = changed[index][:-1] + ("1" if changed[index][-1] != "1" else "0")
algebra_changed = rows.copy()
algebra_index = next(i for i, row in enumerate(rows) if row.startswith("factor_value_f32\t") and ":" not in row.rsplit("\t", 1)[1])
algebra_changed[algebra_index] = algebra_changed[algebra_index][:-1] + ("1" if algebra_changed[algebra_index][-1] != "1" else "0")
unknown = rows.copy()
unknown[0] = "unknown\t" + unknown[0].split("\t", 1)[1]
variants = {
    "removed": rows[1:],
    "duplicated": [*rows, rows[0]],
    "changed-bit": changed,
    "algebra-changed-bit": algebra_changed,
    "missing-algebra": [row for row in rows if not row.startswith("root\t")],
    "unknown": unknown,
    "missing-function": [row for row in rows if not row.startswith("Dimension.pow_ratio\t")],
}
for name, variant in variants.items():
    path = root / f"fault-{name}.tsv"
    path.write_text("\n".join(variant) + "\n", encoding="utf-8")
    run = subprocess.run([str(program), str(path.resolve())], capture_output=True, text=True, timeout=60, check=False)
    if run.returncode == 0 or not run.stdout.splitlines() or not run.stdout.splitlines()[-1].startswith("ERROR: the Blood functions and the table"):
        raise SystemExit(f"Blood accepted faulty table {name}: {run.stdout}{run.stderr}")
    print(f"Blood rejected {name}")
PY_REPLAY

python3 -I tools/check_blood_names.py
python3 -I tools/check_blood_names.py --self-test
# The page holds the program as its first blood block and the output as the text block after "Output:".
awk '/^```blood$/ { block = 1; next } block && /^```$/ { exit } block { print }' blood/README.md > target/blood/program-expected.txt
awk '$0 == "Output:" { marker = 1; next } marker && $0 == "```text" { block = 1; next } block && $0 == "```" { exit } block { print }' blood/README.md > target/blood/example-expected.txt
test -s target/blood/program-expected.txt
test -s target/blood/example-expected.txt
diff -u target/blood/program-expected.txt blood/example/main.blood
target/blood/example-program > target/blood/example-actual.txt
diff -u target/blood/example-expected.txt target/blood/example-actual.txt
