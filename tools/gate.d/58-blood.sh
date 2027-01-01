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
    nice -n 10 blood build check.main -o check-program
)
