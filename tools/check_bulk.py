"""Gate check of the bulk table (standard library only).

Run: python3 -I tools/check_bulk.py [--root DIR].

(a) Each function of the table in src/bulk.rs has a citation in spec/bulk/bulk.yaml, or is named
in docs/missing-citations.txt. (b) Each public function of src/*.rs that fits the table
(parameters only real numbers, measured values and units; a real or measured result) is in the
table. (c) The rustdoc of call_batch has a References part.
"""

import argparse
import importlib.util
import json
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


def joined_text(root: pathlib.Path, rel: str) -> str:
    """Return a file; a joined file that is not there is joined from its folder NAME.d/."""
    path = root / rel
    here = pathlib.Path(__file__).resolve().parent
    if path.is_file() or root != here.parent or rel not in JOINED:
        return path.read_text(encoding="utf-8") if path.is_file() else ""
    spec = importlib.util.spec_from_file_location("parts", here / "parts.py")
    parts = importlib.util.module_from_spec(spec)  # type: ignore[arg-type]
    spec.loader.exec_module(parts)  # type: ignore[union-attr]
    return parts.joined(parts.here(), parts.text_of)[rel]


def listed(root: pathlib.Path) -> set[str]:
    """Return the names in docs/missing-citations.txt."""
    lines = joined_text(root, "docs/missing-citations.txt").splitlines()
    return {x.split("\t")[0].strip() for x in lines if x.strip() and not x.startswith("#")}


def fits(params: str, result: str | None) -> bool:
    """Tell whether a signature fits the table."""
    kinds = [p.split(":", 1)[1].strip() for p in params.split(",") if ":" in p]
    return bool(kinds) and all(k in FIT_PARAMS for k in kinds) and (result or "") in FIT_RESULTS


JAVA_FILE = "java/src/main/java/com/ricemath/unitsglue/UnitsGlue.java"
LANGUAGE_MARKS = (
    ("Rust", "src/bulk.rs", "pub fn call_batch("),
    ("C", "capi/src/lib.rs", "rm_unitsglue_call_batch"),
    ("Python", "python/pyrmathunitsglue/_bulk.py", "def call_batch("),
    ("R", "r/R/unitsglue.R", "call_batch <- function("),
    ("MATLAB", "matlab/src/ricemath_unitsglue_call_batch.m", "function [results, status"),
    ("Fortran", "fortran/src/ricemath_units_glue.f90", "function rm_bulk_convert("),
    ("Go", "go/bulk.go", "func CallBatch("),
    ("Java", JAVA_FILE, "public static int callBatch("),
    ("C#", "csharp/src/UnitsGlue.cs", "public static int CallBatch("),
    ("JavaScript", "wasm/src/lib.rs", "pub fn call_batch("),
)
TIMING_KEYS = {"function", "rows", "loop_ns_per_row", "bulk_ns_per_row"}
JOINED = ("CHANGELOG.md", "docs/missing-citations.txt")
PAGES_WITH_BULK = ("README.md", "CHANGELOG.md", "python/README.md", "docs/c-api.md")


def read(root: pathlib.Path, rel: str) -> str:
    """Return the text of a file of the tree, or an empty text when it is missing."""
    return joined_text(root, rel)


def check_facts(root: pathlib.Path, names: list[str]) -> list[str]:
    """Compare docs/bulk-facts.json with the code and check the shape of its timings."""
    text = read(root, "docs/bulk-facts.json")
    if not text:
        return ["docs/bulk-facts.json is missing"]
    facts = json.loads(text)
    errors = []
    if facts.get("bulk_functions") != len(names):
        errors.append(
            f"docs/bulk-facts.json: bulk_functions is {facts.get('bulk_functions')},"
            f" the table has {len(names)}"
        )
    have = sorted(lang for lang, rel, mark in LANGUAGE_MARKS if mark in read(root, rel))
    if sorted(facts.get("languages", [])) != have:
        errors.append(
            f"docs/bulk-facts.json: languages are {facts.get('languages')}, the code has {have}"
        )
    for row in facts.get("timings", []):
        if set(row) != TIMING_KEYS:
            errors.append(f"docs/bulk-facts.json: a timing has the keys {sorted(row)}")
        elif row["function"] not in names:
            errors.append(f"docs/bulk-facts.json: timing of {row['function']} is not in the table")
    if not facts.get("timings"):
        errors.append("docs/bulk-facts.json: no timings")
    return errors


def check_docs(root: pathlib.Path, names: list[str]) -> list[str]:
    """Check the benchmark table, the Sources lines and the pages that tell of the bulk call."""
    errors = check_facts(root, names)
    bench = read(root, "docs/benchmarks.md")
    for row in ("Python loop", "Bulk call", "Rust loop", "| 1000 |", "| 100000 |", "cargo bench"):
        if row not in bench:
            errors.append(f"docs/benchmarks.md: no '{row}'")
    functions = read(root, "docs/pages/functions.md")
    for name in names:
        section = functions.partition(f"\n### `{name}`\n")[2].split("\n#", 1)[0]
        if "\n- **Sources:**" not in "\n" + section:
            errors.append(f"docs/pages/functions.md: no Sources line for {name}")
    errors += [
        f"{rel}: does not tell of the bulk call"
        for rel in PAGES_WITH_BULK
        if "bulk" not in read(root, rel).lower()
    ]
    return errors


def check(root: pathlib.Path) -> list[str]:
    """Return the faults of the tree at root."""
    errors = []
    names = table_names(root)
    have, gaps = cited(root), listed(root)
    errors += [
        f"bulk function {name} has no citation in spec/bulk/bulk.yaml"
        " and is not in docs/missing-citations.txt"
        for name in names
        if name not in have and name not in gaps
    ]
    for path in sorted((root / "src").glob("*.rs")):
        if path.name == "bulk.rs":
            continue
        found = SIGNATURE.finditer(path.read_text(encoding="utf-8"))
        errors += [
            f"pub fn {m.group(1)} in src/{path.name} fits the bulk table and is not in it"
            for m in found
            if fits(m.group(2), m.group(3)) and m.group(1) not in names
        ]
    docs = (root / "src" / "bulk.rs").read_text(encoding="utf-8")
    if "/// # References" not in docs:
        errors.append("src/bulk.rs: the rustdoc has no '# References' part")
    return errors + check_docs(root, names)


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
