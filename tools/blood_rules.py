"""Check the native Blood sources against the package rules.

Usage: python3 -I tools/blood_rules.py ROOT      ROOT holds Cargo.toml and blood/
       python3 -I tools/blood_rules.py ROOT --count   print the number of test lines
Each failure names the offending file. Exit code 1 when a rule fails.
"""

import re
import sys
from pathlib import Path

MATH = (
    "exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 "
    "sinh cosh tanh cbrt hypot erf erfc"
).split()
WORKSPACE = 'Workspace { members: ["units_glue", "check"], toolchain: "0.0.25" }'


def code(text):
    """The text without line comments."""
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def test_count(root):
    total = 0
    for path in sorted((root / "blood").rglob("*.blood")):
        total += len(re.findall(r'^\s*test\s+"', code(path.read_text(encoding="utf-8")), re.M))
    return total


def check(root):
    out = []
    blood = root / "blood"
    version = re.search(r'^version\s*=\s*"([^"]+)"', (root / "Cargo.toml").read_text(), re.M)
    workspace = blood / "workspace.blood"
    if not workspace.is_file() or workspace.read_text().strip() != WORKSPACE:
        out.append(f"{workspace}: the workspace must be exactly {WORKSPACE}")
    manifest = blood / "units_glue/package.blood"
    want = 'Package { name: "ricemath_units_glue", version: "%s", caps: [] }' % (
        version.group(1) if version else "?"
    )
    text = manifest.read_text() if manifest.is_file() else ""
    if text.strip() != want:
        out.append(f"{manifest}: the library manifest must be exactly {want}")
    for word in ("deps", "test_deps"):
        if re.search(rf"\b{word}\b", code(text)):
            out.append(f"{manifest}: the library manifest has {word}")
    for path in sorted(blood.rglob("package.blood")):
        if re.search(r"\bffi\b", code(path.read_text())):
            out.append(f"{path}: the manifest has an ffi entry")
    for path in sorted(blood.rglob("*.blood")):
        body = code(path.read_text())
        if re.search(r"\bextern\b", body):
            out.append(f"{path}: extern outside a comment")
        in_library = "units_glue" in path.parts
        if in_library and not path.name.endswith("_tests.blood") and "std.sys." in body:
            out.append(f"{path}: std.sys. in non-test library source")
        if in_library:
            for name in MATH:
                if re.search(rf"\.{name}\s*\(", body):
                    out.append(f"{path}: standard library call {name}")
    return out


if __name__ == "__main__":
    base = Path(sys.argv[1])
    if "--count" in sys.argv:
        print(test_count(base))
        raise SystemExit(0)
    problems = check(base)
    for line in problems:
        print(f"ERROR: {line}")
    raise SystemExit(1 if problems else 0)
