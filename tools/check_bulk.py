"""Gate check of the bulk table (standard library only): python3 -I tools/check_bulk.py [--root DIR].

(a) Each function of the table in src/bulk.rs has a citation in spec/bulk/bulk.yaml, or is named
in docs/missing-citations.txt. (b) Each public function of src/*.rs that fits the table
(parameters only real numbers, measured values and units; a real or measured result) is in the
table. (c) The rustdoc of call_batch has a References part.
"""

import argparse
import pathlib
import re
import sys

FIT_PARAMS = {"T", "f32", "f64", "&Unit", "Measured<T>"}
FIT_RESULTS = {"T", "f32", "f64", "Measured<T>", "Result<T, Error>", "Result<Measured<T>, Error>"}
SIGNATURE = re.compile(
    r"^pub fn (\w+)(?:<[^>]*>)?\(([^)]*)\)\s*(?:->\s*([^{;]+?))?\s*\{", re.MULTILINE
)


def table_names(root: pathlib.Path) -> list[str]:
    """Return the names in the table of src/bulk.rs."""
    text = (root / "src" / "bulk.rs").read_text(encoding="utf-8")
    return re.findall(r'^\s+name: "(\w+)",', text, re.MULTILINE)


def cited(root: pathlib.Path) -> set[str]:
    """Return the table functions that have at least one citation entry in the spec."""
    text = (root / "spec" / "bulk" / "bulk.yaml").read_text(encoding="utf-8")
    found = set()
    for block in re.split(r"^  - name: ", text, flags=re.MULTILINE)[1:]:
        name = block.split("\n", 1)[0].strip()
        if re.search(r"^\s+- source:", block, re.MULTILINE):
            found.add(name)
    return found


def listed(root: pathlib.Path) -> set[str]:
    """Return the names in docs/missing-citations.txt."""
    path = root / "docs" / "missing-citations.txt"
    lines = path.read_text(encoding="utf-8").splitlines() if path.is_file() else []
    return {x.strip() for x in lines if x.strip() and not x.startswith("#")}


def fits(params: str, result: str | None) -> bool:
    """Tell whether a signature fits the table."""
    kinds = [p.split(":", 1)[1].strip() for p in params.split(",") if ":" in p]
    return bool(kinds) and all(k in FIT_PARAMS for k in kinds) and (result or "") in FIT_RESULTS


def check(root: pathlib.Path) -> list[str]:
    """Return the faults of the tree at root."""
    errors = []
    names = table_names(root)
    have, gaps = cited(root), listed(root)
    for name in names:
        if name not in have and name not in gaps:
            errors.append(
                f"bulk function {name} has no citation in spec/bulk/bulk.yaml"
                " and is not in docs/missing-citations.txt"
            )
    for path in sorted((root / "src").glob("*.rs")):
        if path.name == "bulk.rs":
            continue
        for m in SIGNATURE.finditer(path.read_text(encoding="utf-8")):
            if fits(m.group(2), m.group(3)) and m.group(1) not in names:
                errors.append(
                    f"pub fn {m.group(1)} in src/{path.name} fits the bulk table and is not in it"
                )
    docs = (root / "src" / "bulk.rs").read_text(encoding="utf-8")
    if "/// # References" not in docs:
        errors.append("src/bulk.rs: the rustdoc has no '# References' part")
    return errors


def main() -> int:
    """Run the check; return the exit code."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    root = pathlib.Path(parser.parse_args().root)
    errors = check(root)
    for e in errors:
        print(f"check_bulk: {e}", file=sys.stderr)
    if not errors:
        print(f"check_bulk: {len(table_names(root))} bulk functions, all consistent")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
