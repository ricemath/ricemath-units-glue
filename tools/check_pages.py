"""Gate check of docs/pages/functions.md and each user page: check_pages.py [--self-test]."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-units-glue/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
_LINKS = (  # (name, page) pairs: a page that starts with "#" is a section of UC
    *("Rust|README.md", "Go|go/README.md", "Python|python/README.md"),
    *("JavaScript and TypeScript|wasm/js/README.md", "C|docs/c-api.md"),
    *(
        "R|r/README.md",
        "Perl|docs/perl.md",
        "Java|java/README.md",
    ),
    *("Ada|docs/ada.md", "Kotlin|kotlin/README.md"),
    *("Fortran|fortran/README.md", "MATLAB and Octave|docs/matlab.md"),
    *("C# and .NET|csharp/README.md", "Excel|docs/excel.md"),
    *("PHP|php/README.md", "Swift|swift/README.md"),
    *("Visual Basic|vb/README.md", "COBOL|cobol/README.md"),
    "Blood|blood/README.md",
)
_PAIRS = [x.split("|") for x in _LINKS]
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{a}]({UC + b[1:] if b[0] == '#' else BASE + b})" for a, b in _PAIRS
)
LICENCE = "[MIT licence](" + BASE + "LICENSE-MIT) or the [Apache Licence 2.0](" + BASE
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    + LICENCE
    + "LICENSE-APACHE), at your option.\n\n"
    + MARK
)
BANNED = r"factory-progress|dev-0|PLAN\.md|mutants|lint standard|fixture|route [OX]"
BANNED += r"|names no overlap"
REGISTRY_ABSENCE = re.compile(
    r"\b(?:not\s+(?:yet\s+)?(?:on|in)|unpublished|no\s+(?:package\s+)?registry|"
    r"in\s+no\s+(?:store|package\s+registry))\b.{0,80}"
    r"\b(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io|Alire|package\s+index|registry)\b"
    r"|\b(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io|Alire|package\s+index)\b.{0,80}"
    r"\b(?:not\s+(?:yet\s+)?(?:on|in)|unpublished|no\s+(?:package\s+)?registry)\b",
    re.IGNORECASE,
)
NO_FUNCTIONS = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"
PAGES = (
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "java/README.md",
    "swift/README.md",
    "vb/README.md",
    "kotlin/README.md",
    "php/README.md",
    "csharp/README.md",
    "r/README.md",
    "blood/README.md",
)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.lower().replace("_", "")


def root_functions(lib: str) -> list[str]:
    """Return the public function names that src/lib.rs re-exports at the crate root."""
    pattern = r"^pub use (?:algebra|batch|convert|format|lookup|parse|signature)::(\{[^}]*\}|\w+);"
    groups = re.findall(pattern, lib, re.MULTILINE)
    # Generated forms follow their plain functions on user pages.
    generated = {
        name
        for path in (ROOT / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+(?:_f32|_ratio))\b", path.read_text(), re.MULTILINE)
    }
    return [
        n for g in groups for n in re.findall(r"\w+", g)
        if n[0].islower() and n not in generated
    ]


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
        elif lines and line.strip() and line[0] not in "*-":
            lines.append(line.strip())
        elif lines:
            break
    return " ".join(lines).strip()


def header_name(title: str) -> str:
    """Return the function name in a header: the first code span or the first word."""
    quoted = re.search(r"`([^`]+)`", title)
    word = quoted.group(1) if quoted else title.split(" ", 1)[0]
    return word.split("(")[0].split("::")[-1]


def function_paragraphs(text: str, level: int) -> dict[str, str]:
    """Map each normalised header name of one level to its In plain words paragraph."""
    return {norm(header_name(t)): plain_paragraph(b) for lv, t, b in sections(text) if lv == level}


def check_functions(text: str, names: list[str]) -> list[str]:
    """Check that each function has a ### header and an In plain words paragraph."""
    found = function_paragraphs(text, 3)
    kind = ["no ### header", "no 'In plain words' paragraph"]
    return [
        f"functions.md: {kind[norm(n) in found]} for the function {n}"
        for n in names
        if not found.get(norm(n))
    ]


def check_common(name: str, text: str) -> list[str]:
    """Check the Languages line, the footer, Release notes and the banned text."""
    errors = [
        f"{name}: the {w} is missing or changed"
        for w, t in (("Languages line", LANGUAGES), ("footer text", FOOTER))
        if t not in text
    ]
    if name.rsplit("/", 1)[-1] not in NO_FUNCTIONS and "\n## Release notes" not in "\n" + text:
        errors.append(name + ": the section '## Release notes' is missing")
    main, _, tech = ("\n" + text).partition("\n## Technical notes")
    if re.search(r"^## ", tech, re.MULTILINE):
        main = text
        errors.append(name + ": '## Technical notes' is not the last section")
    errors += [f"{name}: banned text: {word}" for word in re.findall(BANNED, main)]
    errors += [
        f"{name}: registry availability claim: {match.group(0)}"
        for match in REGISTRY_ABSENCE.finditer(main)
    ]
    if name in {"csharp/README.md", "java/README.md"}:
        if not re.search(r"(?m)^```", main):
            errors.append(f"{name}: install command is missing")
        commands = {
            "csharp/README.md": ("dotnet add package RiceMath.UnitsGlue --version 0.1.2",),
            "java/README.md": (
                "<artifactId>ricemath-units-glue</artifactId>",
                "implementation 'com.ricemath:ricemath-units-glue:0.1.2'",
            ),
        }[name]
        source = "If the registry does not have this version, build it from the source."
        if source not in main or any(
            command not in main or main.index(command) > main.index(source)
            for command in commands
        ):
            errors.append(f"{name}: install command must come before the conditional source build")
    return errors


def check_page(name: str, text: str, names: list[str], plain: dict[str, str]) -> list[str]:
    """Return the faults of one page; a page without the user-page line has none."""
    if MARK not in text:
        return []
    errors = check_common(name, text)
    if name.rsplit("/", 1)[-1] in NO_FUNCTIONS:
        return errors
    lines = re.findall(r"^Not in this language: (.*)$", text, re.MULTILINE)
    left = {norm(n) for line in lines for n in re.findall(r"\w+", line)}
    seen: set[str] = set()
    for _, title, body in sections(text):
        word = norm(header_name(title))
        word = word[3:] if word.startswith("new") and word[3:] in plain else word
        if word in plain:
            seen.add(word)
            if plain[word] not in " ".join(body.split()):
                errors.append(f"{name}: the 'In plain words' text of {word} changed")
    for row in re.findall(r"^\| *`(\w+)` *\|(.*)$", text, re.MULTILINE):
        word = norm(row[0])
        if word in plain:
            seen.add(word)
            if plain[word] not in " ".join(row[1].split()):
                errors.append(f"{name}: the 'In plain words' text of {word} changed")
    gone = [n for n in names if norm(n) not in seen | left]
    return errors + [
        f"{name}: the function {n} has no section and no 'Not in this language' line" for n in gone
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
    body = "### `rafter_length`\n" + PLAIN + " How long.\n\n### `slope`\n" + PLAIN
    good = f"# T\n{LANGUAGES}\n\n{body} How steep.\n\n## Release notes\nNone.\n\n{FOOTER}\n"
    plain = function_paragraphs(good, 3)
    assert plain == {"rafterlength": "How long.", "slope": "How steep."}
    assert not check_functions(good, names)
    assert check_functions(good.replace("### `slope`", "### `other`"), names)
    assert check_functions(good.replace(PLAIN, "Steep."), names)
    renamed = good.replace("rafter_length", "RafterLength").replace("slope", "NewSlope")
    assert not check_page("p.md", renamed, names, plain)
    nofn = good.replace("### `slope`", "### `x`")
    tech = "\n## Technical notes\nPLAN.md\n"
    cases = (
        (nofn, nofn + "Not in this language: slope\n"),
        (good.replace("How long.", "How far."), good),
        (good.replace("Kevin J. Rice", "Someone"), good),
        (good.replace("**Languages:**", "**Tongues:**"), good),
        (good.replace("## Release notes", "## News"), good),
        (good.replace("None.", "See PLAN.md."), good + tech),
    )
    for bad, fine in cases:
        result = check_page("p.md", bad, names, plain)
        assert result, bad
        assert all(line.startswith("p.md: ") for line in result), bad
        assert not check_page("p.md", fine, names, plain)
    registry_bad = good.replace(
        "## Release notes", "The package is not on NuGet yet.\n\n## Release notes"
    )
    registry_errors = check_page("p.md", registry_bad, names, plain)
    assert any("p.md: registry availability claim" in error for error in registry_errors), (
        registry_errors
    )
    assert not check_page("p.md", good, names, plain)
    print("check_pages: self-test passed")


def main() -> int:
    """Run the self-test or check the repository; return the exit status."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    errors = check_repo()
    print("\n".join("check_pages: " + line for line in errors) or "check_pages: pages correct")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
