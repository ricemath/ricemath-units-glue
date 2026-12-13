"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Run: python3 -I tools/check_pages.py [--self-test]. Standard library only.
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
LANGUAGES = "**Languages:** " + " | ".join("[%s](%s)" % link for link in _LINKS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n" + MARK
)
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O", "route X",
          "not yet published", "names no overlap")
NO_NOTES = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"
MODULES = "algebra|batch|convert|format|lookup|parse|signature"


def norm(name):
    return name.lower().replace("_", "")


def root_functions(lib):
    names = []
    for match in re.finditer(r"^pub use (?:%s)::(\{[^}]*\}|\w+);" % MODULES, lib, re.M):
        names += [n for n in re.findall(r"\w+", match.group(1)) if n[0].islower()]
    return names


def sections(text):
    """Return (level, title, body) for each header outside code fences."""
    found, fence = [], False
    for line in text.split("\n"):
        if line.startswith("```"):
            fence = not fence
        head = None if fence else re.match(r"(#{1,6}) +(.*)", line)
        if head:
            found.append([len(head.group(1)), head.group(2), []])
        elif found:
            found[-1][2].append(line)
    return [(lv, title, "\n".join(body)) for lv, title, body in found]


def plain_paragraph(body):
    lines, taking = [], False
    for line in body.split("\n"):
        if line.startswith(PLAIN):
            taking, line = True, line[len(PLAIN):]
        elif not taking or not line.strip() or line.startswith("**"):
            if taking:
                break
            continue
        lines.append(line.strip())
    return " ".join(lines).strip()


def header_name(title):
    quoted = re.search(r"`([^`]+)`", title)
    word = quoted.group(1) if quoted else title.split(" ")[0]
    return word.split("(")[0].split("::")[-1]


def function_paragraphs(text, level):
    return {norm(header_name(t)): plain_paragraph(b) for lv, t, b in sections(text) if lv == level}


def check_functions(text, names):
    errors, found = [], function_paragraphs(text, 3)
    for name in names:
        if name not in found:
            errors.append("functions.md: no ### header for the function " + name)
        elif not found[name]:
            errors.append("functions.md: no 'In plain words' paragraph for the function " + name)
    return errors


def check_page(name, text, names, plain):
    if MARK not in text:
        return []
    errors = []
    if LANGUAGES not in text:
        errors.append(name + ": the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(name + ": the footer text is missing or changed")
    if name.rsplit("/", 1)[-1] not in NO_NOTES and "\n## Release notes" not in "\n" + text:
        errors.append(name + ": the section '## Release notes' is missing")
    main, tech = text, ""
    if "\n## Technical notes" in "\n" + text:
        main, tech = ("\n" + text).split("\n## Technical notes", 1)
    if re.search(r"^## ", tech, re.M):
        main = text
        errors.append(name + ": '## Technical notes' is not the last section")
    errors += [name + ": banned text: " + word for word in BANNED if word in main]
    if name.rsplit("/", 1)[-1] == "functions.md":
        return errors
    left = {norm(n) for line in re.findall(r"^Not in this language: (.*)$", text, re.M)
            for n in re.findall(r"\w+", line)}
    seen = set()
    for _, title, body in sections(text):
        word = norm(header_name(title))
        word = word[3:] if word.startswith("new") and word[3:] in plain else word
        if word in plain:
            seen.add(word)
            if " ".join(body.split()).find(plain[word]) < 0 or not plain[word]:
                errors.append(name + ": the 'In plain words' paragraph of " + word + " differs from functions.md")
    errors += [name + ": the function " + n + " has no section and no 'Not in this language' line"
               for n in names if norm(n) not in seen and norm(n) not in left]
    return errors


def check_repo():
    lib = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    names = root_functions(lib)
    fpath = ROOT / "docs/pages/functions.md"
    ftext = fpath.read_text(encoding="utf-8")
    errors = check_functions(ftext, [norm(n) for n in names])
    plain = function_paragraphs(ftext, 3)
    paths = [ROOT / p for p in ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")]
    paths += sorted((ROOT / "docs").glob("*.md")) + sorted((ROOT / "docs/pages").glob("*.md"))
    for path in paths:
        if path.is_file():
            rel = path.relative_to(ROOT).as_posix()
            errors += check_page(rel, path.read_text(encoding="utf-8"), names, plain)
    return errors


def self_test():
    names = ["rafter_length", "slope"]
    good = "# T\n" + LANGUAGES + "\n\n### `rafter_length`\n\n" + PLAIN + " How long.\n\n**Result:** x\n\n"
    good += "### `slope`\n\n" + PLAIN + " How steep.\n\n## Release notes\n\nNone.\n\n" + FOOTER + "\n"
    assert check_functions(good, ["rafterlength", "slope"]) == []
    assert check_functions(good.replace("### `slope`", "### `other`"), ["slope"])
    assert check_functions(good.replace(PLAIN + " How steep.", "Steep."), ["slope"])
    plain = function_paragraphs(good, 3)
    assert plain == {"rafterlength": "How long.", "slope": "How steep."}
    page = good.replace("rafter_length", "RafterLength").replace("slope", "NewSlope")
    assert check_page("p.md", page, names, plain) == []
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
        assert result and all(line.startswith("p.md: ") for line in result), label
    assert not check_page("p.md", good.replace("None.", "x") + "\n## Technical notes\n\nPLAN.md\n", names, plain)
    assert check_page("p.md", good.replace(MARK, MARK + "\n") + "\nNot in this language: slope\n", ["rafter_length"],
                      plain) == []
    print("check_pages: self-test passed")


def main():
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
