"""Gate check of the public names of src/ against blood/: check_blood_names.py [--self-test].

A public function of src/ must be a public function of blood/units_glue/, end with one of the
number-form endings that the page lists, or be named in the line "Not in this language:" of
blood/README.md. Each "// Not ported: NAME" line of blood/units_glue/ must be named there too.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ENDINGS = ("_ratio", "_i64", "_u", "_propagate")


def rust_names(root: Path) -> set[str]:
    """Return the public function names of src/, without the test modules."""
    names: set[str] = set()
    for path in sorted((root / "src").rglob("*.rs")):
        text = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        names.update(re.findall(r"^\s*pub fn (\w+)", text, re.MULTILINE))
    return names


def blood_names(root: Path) -> tuple[set[str], set[str]]:
    """Return the public names of the package and the names of its Not ported lines."""
    public: set[str] = set()
    ported: set[str] = set()
    for path in sorted((root / "blood/units_glue").glob("*.blood")):
        text = path.read_text(encoding="utf-8")
        if not path.name.endswith("_tests.blood"):
            public.update(re.findall(r"^pub fn (?:\w+\.)?(\w+)", text, re.MULTILINE))
        ported.update(re.findall(r"^// Not ported: (\w+):", text, re.MULTILINE))
    return public, ported


def page_line(text: str) -> set[str]:
    """Return the words of the line "Not in this language:" of the page."""
    lines = re.findall(r"^Not in this language: (.*)$", text, re.MULTILINE)
    return {word for line in lines for word in re.findall(r"\w+", line)}


def problems(rust: set[str], public: set[str], ported: set[str], page: set[str]) -> list[str]:
    """Return one message for each name that is in neither place."""
    out = [
        f"the function {n} of src/ is not in blood/units_glue/ and not in the line 'Not in this language:'"
        for n in sorted(rust - public - page)
        if not n.endswith(ENDINGS)
    ]
    out += [
        f"the function {n} has a line '// Not ported' and is not in the line 'Not in this language:'"
        for n in sorted(ported - page)
    ]
    out += [f"the ending {e} is not in the line 'Not in this language:'" for e in ENDINGS if e not in page]
    return out


def self_test() -> None:
    """Check each fault case."""
    page = {"_ratio", "_i64", "_u", "_propagate"}
    assert not problems({"a"}, {"a"}, set(), page)
    assert problems({"a", "b"}, {"a"}, set(), page)
    assert not problems({"a", "b"}, {"a"}, set(), page | {"b"})
    assert not problems({"a", "a_u"}, {"a"}, set(), page)
    assert problems({"a"}, {"a"}, {"c"}, page)
    print("check_blood_names: self-test passed")


def main() -> int:
    """Run the self-test or the check; return the exit status."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    page_text = (ROOT / "blood/README.md").read_text(encoding="utf-8")
    public, ported = blood_names(ROOT)
    words = page_line(page_text)
    # The endings are written in the line with their underscore; \w+ keeps it.
    errors = problems(rust_names(ROOT), public, ported, words)
    print("\n".join("check_blood_names: " + e for e in errors) or "check_blood_names: names correct")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
