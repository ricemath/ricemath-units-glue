step "Blood: native numbers, check, tests and lint (offline)"
command -v blood >/dev/null 2>&1 || { printf 'MISSING TOOL: blood\n' >&2; exit 1; }
# Always copy sources afresh; compiler stores and prior test verdicts stay out.
python3 -I - <<'PY_BLOOD'
from pathlib import Path
import shutil

work = Path("target/blood/work")
if work.exists():
    shutil.rmtree(work)
shutil.copytree("blood", work, ignore=shutil.ignore_patterns(".blood"))
PY_BLOOD
(
    cd target/blood/work
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood --version
    nice -n 10 blood check
    nice -n 10 blood test --engine native
    nice -n 10 blood lint
    nice -n 10 blood build check.main -o ../check-program
)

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
unknown = rows.copy()
unknown[0] = "unknown\t" + unknown[0].split("\t", 1)[1]
variants = {
    "removed": rows[1:],
    "duplicated": [*rows, rows[0]],
    "changed-bit": changed,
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
