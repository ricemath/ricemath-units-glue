"""Gate check: docs/pages/functions.md and every page with the user-page line.

Usage: python3 -I tools/check_pages.py [--self-test]. Standard library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-units-glue/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
_LINKS = (
    ("Rust", BASE + "README.md"),
    ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"),
    ("R (under construction)", UC + "r"),
    ("Perl", BASE + "docs/perl.md"),
    ("Java (under construction)", UC + "java"),
    ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"),
    ("Excel", BASE + "docs/excel.md"),
    ("PHP (under construction)", UC + "php"),
    ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
)
LANGUAGES = "**Languages:** " + " | ".join("[" + a + "](" + b + ")" for a, b in _LINKS)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + BASE
    + "LICENSE-MIT) or the [Apache Licence 2.0]("
    + BASE
    + "LICENSE-APACHE), at your option.\n\n"
    + MARK
)
BANNED = (
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
)
NO_FUNCTIONS = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"
MODULES = "algebra|batch|convert|format|lookup|parse|signature"
PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.lower().replace("_", "")


def root_functions(lib: str) -> list[str]:
    """Return the public function names that src/lib.rs re-exports at the crate root."""
    names: list[str] = []
    pattern = r"^pub use (?:" + MODULES + r")::(\{[^}]*\}|\w+);"
    for match in re.finditer(pattern, lib, re.MULTILINE):
        names += [n for n in re.findall(r"\w+", match.group(1)) if n[0].islower()]
    return names


def sections(text: str) -> list[tuple[int, str, str]]:
    """Return (level, title, body) for each header outside code fences."""
    found: list[list] = []
    fence = False
    for line in text.split("\n"):
        fence = fence != line.startswith("```")
        head = None if fence else re.match(r"(#{1,6}) +(.*)", line)
        if head:
            found.append([len(head.group(1)), head.group(2), []])
        elif found:
            found[-1][2].append(line)
    return [(lv, title, "\n".join(body)) for lv, title, body in found]


def plain_paragraph(body: str) -> str:
    """Return the text of the In plain words paragraph in a section body."""
    lines: list[str] = []
    for line in body.split("\n"):
        if line.startswith(PLAIN):
            lines.append(line[len(PLAIN) :].strip())
        elif lines and line.strip() and not line.startswith("**"):
            lines.append(line.strip())
        elif lines:
            break
    return " ".join(lines).strip()


def header_name(title: str) -> str:
    """Return the function name in a header: the first code span or the first word."""
    quoted = re.search(r"`([^`]+)`", title)
    word = quoted.group(1) if quoted else title.split(" ")[0]
    return word.split("(")[0].split("::")[-1]


def function_paragraphs(text: str, level: int) -> dict[str, str]:
    """Map each normalised header name of one level to its In plain words paragraph."""
    return {norm(header_name(t)): plain_paragraph(b) for lv, t, b in sections(text) if lv == level}


def check_functions(text: str, names: list[str]) -> list[str]:
    """Check that each function has a ### header and an In plain words paragraph."""
    errors: list[str] = []
    found = function_paragraphs(text, 3)
    for name in names:
        if norm(name) not in found:
            errors.append("functions.md: no ### header for the function " + name)
        elif not found[norm(name)]:
            errors.append("functions.md: no 'In plain words' paragraph for the function " + name)
    return errors


def check_common(name: str, text: str) -> list[str]:
    """Check the Languages line, the footer, Release notes and the banned text."""
    errors: list[str] = []
    if LANGUAGES not in text:
        errors.append(name + ": the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(name + ": the footer text is missing or changed")
    if name.rsplit("/", 1)[-1] not in NO_FUNCTIONS and "\n## Release notes" not in "\n" + text:
        errors.append(name + ": the section '## Release notes' is missing")
    main, _, tech = ("\n" + text).partition("\n## Technical notes")
    if re.search(r"^## ", tech, re.MULTILINE):
        main = text
        errors.append(name + ": '## Technical notes' is not the last section")
    return errors + [name + ": banned text: " + word for word in BANNED if word in main]


def check_page(name: str, text: str, names: list[str], plain: dict[str, str]) -> list[str]:
    """Return the faults of one page; a page without the user-page line has none."""
    if MARK not in text:
        return []
    errors = check_common(name, text)
    if name.rsplit("/", 1)[-1] in NO_FUNCTIONS:
        return errors
    pattern = r"^Not in this language: (.*)$"
    lines = re.findall(pattern, text, re.MULTILINE)
    left = {norm(n) for line in lines for n in re.findall(r"\w+", line)}
    seen: set[str] = set()
    for _, title, body in sections(text):
        word = norm(header_name(title))
        word = word[3:] if word.startswith("new") and word[3:] in plain else word
        if word in plain:
            seen.add(word)
            if plain[word] not in " ".join(body.split()):
                errors.append(name + ": the 'In plain words' text of " + word + " changed")
    return errors + [
        name + ": the function " + n + " has no section and no 'Not in this language' line"
        for n in names
        if norm(n) not in seen and norm(n) not in left
    ]


def check_repo() -> list[str]:
    """Check functions.md against src/lib.rs and then every user page."""
    names = root_functions((ROOT / "src/lib.rs").read_text(encoding="utf-8"))
    ftext = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    errors = check_functions(ftext, names)
    plain = function_paragraphs(ftext, 3)
    paths = [ROOT / p for p in PAGES]
    paths += sorted((ROOT / "docs").glob("*.md")) + sorted((ROOT / "docs/pages").glob("*.md"))
    for path in paths:
        if path.is_file():
            rel = path.relative_to(ROOT).as_posix()
            errors += check_page(rel, path.read_text(encoding="utf-8"), names, plain)
    return errors


def self_test() -> None:
    """Run each fault case on a small page and check the message."""
    names = ["rafter_length", "slope"]
    good = "# T\n" + LANGUAGES + "\n\n### `rafter_length`\n\n" + PLAIN + " How long.\n\n"
    good += "**Result:** x\n\n### `slope`\n\n" + PLAIN + " How steep.\n\n## Release notes\n\n"
    good += "None.\n\n" + FOOTER + "\n"
    plain = function_paragraphs(good, 3)
    assert plain == {"rafterlength": "How long.", "slope": "How steep."}
    assert check_functions(good, names) == []
    assert check_functions(good.replace("### `slope`", "### `other`"), names)
    assert check_functions(good.replace(PLAIN + " How steep.", "Steep."), names)
    assert check_page("p.md", good, names, plain) == []
    renamed = good.replace("rafter_length", "RafterLength").replace("slope", "NewSlope")
    assert check_page("p.md", renamed, names, plain) == []
    assert check_page("p.md", good.replace(MARK, ""), names, plain) == []
    cases = {
        "missing function": good.replace("### `slope`", "### `x`"),
        "changed plain words": good.replace("How long.", "How far."),
        "missing footer": good.replace("Kevin J. Rice", "Someone"),
        "missing Languages line": good.replace("**Languages:**", "**Tongues:**"),
        "missing Release notes": good.replace("## Release notes", "## News"),
        "banned text": good.replace("None.", "See PLAN.md."),
    }
    for label, text in cases.items():
        result = check_page("p.md", text, names, plain)
        assert len(result) > 0, label
        assert all(line.startswith("p.md: ") for line in result), label
    tail = "\n## Technical notes\n\nPLAN.md\n"
    assert check_page("p.md", good + tail, names, plain) == []
    assert check_page("p.md", good + tail + "\n## More\n", names, plain)
    left = good.replace("### `slope`", "### `x`") + "\nNot in this language: slope\n"
    assert check_page("p.md", left, names, plain) == []
    print("check_pages: self-test passed")


def main() -> int:
    """Run the self-test or check the repository; return the exit status."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    errors = check_repo()
    for line in errors:
        print("check_pages: " + line)
    if not errors:
        print("check_pages: the pages are correct")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
