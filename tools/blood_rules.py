"""Check the native Blood sources against the package rules.

Usage: python3 -I tools/blood_rules.py ROOT      ROOT holds Cargo.toml and blood/
       python3 -I tools/blood_rules.py ROOT --count   print the number of test lines
Each failure names the offending file. Exit code 1 when a rule fails.
"""

import re
import sys
from pathlib import Path

MATH = [
    "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin", "cos",
    "sin_cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh",
    "cbrt", "hypot", "erf", "erfc",
]
WORKSPACE = (
    'Workspace { members: ["units_glue", "check", "example", "bench"], '
    'toolchain: "0.0.25" }'
)


def code(text: str) -> str:
    """Return the text without line comments."""
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def test_count(root: Path) -> int:
    """Count the test lines of all Blood sources."""
    total = 0
    for path in sorted((root / "blood").rglob("*.blood")):
        body = code(path.read_text(encoding="utf-8"))
        total += len(re.findall(r'^\s*test\s+"', body, re.MULTILINE))
    return total


def manifest_problems(root: Path, blood: Path) -> list[str]:
    """Return the manifest rule failures."""
    out: list[str] = []
    version = re.search(
        r'^version\s*=\s*"([^"]+)"', (root / "Cargo.toml").read_text(), re.MULTILINE
    )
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
    out.extend(
        f"{manifest}: the library manifest has {word}"
        for word in ("deps", "test_deps")
        if re.search(rf"\b{word}\b", code(text))
    )
    out.extend(
        f"{path}: the manifest has an ffi entry"
        for path in sorted(blood.rglob("package.blood"))
        if re.search(r"\bffi\b", code(path.read_text()))
    )
    return out


def source_problems(path: Path, body: str) -> list[str]:
    """Return the source rule failures of one file."""
    out: list[str] = []
    if re.search(r"\bextern\b", body):
        out.append(f"{path}: extern outside a comment")
    if "units_glue" not in path.parts:
        return out
    if not path.name.endswith("_tests.blood") and "std.sys." in body:
        out.append(f"{path}: std.sys. in non-test library source")
    out.extend(
        f"{path}: standard library call {name}"
        for name in MATH
        if re.search(rf"\.{name}\s*\(", body)
    )
    return out


def check(root: Path) -> list[str]:
    """Return all rule failures under root."""
    blood = root / "blood"
    out = manifest_problems(root, blood)
    for path in sorted(blood.rglob("*.blood")):
        out.extend(source_problems(path, code(path.read_text())))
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
