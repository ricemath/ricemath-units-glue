"""Bibliography register check and writer: python3 -I tools/bibliography.py (--check | --write).

Reads docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/missing-citations.txt,
docs/bibliography/first-gaps.txt and docs/methods/<module>.md. Checks the register against the public
functions of src/ and writes works.bib, docs/pages/bibliography.md, the `# References` part of the
rustdoc of each function, the Sources lines of docs/pages/functions.md and the README line.
Options: --root DIR (default: the repository), --modules a,b (default: the modules of the register).
Python standard library only.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = (
    "algebra,batch,convert,dimension,format,lookup,parse,rational,signature,uncertain,unit"
)
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
README_START = "<!-- bibliography:start -->"
README_END = "<!-- bibliography:end -->"
DERIVED_MARKS = ("**Derivation.**", "**Definition.**")


def scan(root: pathlib.Path, modules: list[str]) -> dict[str, tuple[str, int]]:
    """Return {public function name: (module, line)}; a method is `Type::name`."""
    found: dict[str, tuple[str, int]] = {}
    for mod in modules:
        path = root / "src" / f"{mod}.rs"
        if not path.is_file():
            continue
        owner = None
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if line.startswith("#[cfg(test)]"):
                break
            m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)", line)
            if m and " for " not in line:
                owner = m.group(1)
            elif line.startswith("}"):
                owner = None
            m = re.match(r"pub (?:const )?fn (\w+)", line)
            if m:
                found[m.group(1)] = (mod, number)
            m = re.match(r"    pub (?:const )?fn (\w+)", line)
            if m and owner:
                found[f"{owner}::{m.group(1)}"] = (mod, number)
    return found


def slug(heading: str) -> str:
    """GitHub style anchor of a heading."""
    text = re.sub(r"[^a-z0-9 _-]", "", heading.lower().replace("`", ""))
    return text.strip().replace(" ", "-")


def sections(root: pathlib.Path, mod: str) -> dict[str, str]:
    """Return {anchor: body} of docs/methods/<mod>.md."""
    path = root / "docs" / "methods" / f"{mod}.md"
    out: dict[str, str] = {}
    if not path.is_file():
        return out
    anchor = None
    for line in path.read_text(encoding="utf-8").splitlines():
        m = re.match(r"#{2,4}\s+(.*)", line)
        if m:
            anchor = slug(m.group(1))
            out[anchor] = ""
        elif anchor is not None:
            out[anchor] += line + "\n"
    return out


def load(root: pathlib.Path):
    """Read the register files."""
    bib = root / "docs" / "bibliography"
    works = tomllib.loads((bib / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((bib / "functions.toml").read_text(encoding="utf-8"))
    gaps: dict[str, str] = {}
    gap_path = root / "docs" / "missing-citations.txt"
    if gap_path.is_file():
        for line in gap_path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                gaps[name.strip()] = reason.strip()
    first_path = bib / "first-gaps.txt"
    first = set()
    if first_path.is_file():
        first = {x.strip() for x in first_path.read_text(encoding="utf-8").splitlines()
                 if x.strip() and not x.startswith("#")}
    return works, funcs, gaps, first


def entry_for(name: str, funcs: dict) -> tuple[str, dict] | None:
    """Find the entry of a function: exact, or `Type::*`."""
    if name in funcs:
        return name, funcs[name]
    if "::" in name:
        wild = name.split("::", 1)[0] + "::*"
        if wild in funcs:
            return wild, funcs[wild]
    return None


def method_parts(entry: dict) -> tuple[str, str] | None:
    """Split the `method` key into (module, anchor)."""
    m = re.fullmatch(r"docs/methods/(\w+)\.md#([\w-]+)", entry.get("method", ""))
    return (m.group(1), m.group(2)) if m else None


def complete(key: str, funcs: dict, works: dict, root: pathlib.Path, seen=()) -> bool:
    """Tell whether a function entry is complete (see docs/bibliography/README.md)."""
    entry = funcs.get(key)
    if entry is None or key in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        of = entry.get("of", "")
        target = of if of in funcs else (of.split("::")[0] + "::*" if "::" in of else of)
        return complete(target, funcs, works, root, (*seen, key))
    if kind in ("definition", "derived"):
        parts = method_parts(entry)
        if not parts:
            return False
        body = sections(root, parts[0]).get(parts[1], "")
        return any(mark in body for mark in DERIVED_MARKS)
    for ref in entry.get("refs", []):
        if ref.get("read") in ("direct", "via") and ref.get("locator") not in (None, "", "missing"):
            return True
    return False


def check_register(root, funcs, works, gaps, first, found, errors):
    """Fill `errors` with the register failures."""
    for name, (mod, line) in sorted(found.items()):
        hit = entry_for(name, funcs)
        if hit is None:
            if name not in gaps:
                errors.append(
                    f"src/{mod}.rs:{line}: {name} has no entry; add [\"{name}\"] to "
                    "docs/bibliography/functions.toml (and a method section), or list it in "
                    "docs/missing-citations.txt as name<TAB>reason"
                )
            continue
        key = hit[0]
        done = complete(key, funcs, works, root)
        if done and name in gaps:
            errors.append(f"{name}: complete but listed in docs/missing-citations.txt; remove the line")
        if not done and name not in gaps:
            errors.append(
                f"{name}: not complete; give it a ref with a locator and read direct or via, a "
                "derivation in its method section, or add name<TAB>reason to docs/missing-citations.txt"
            )
    for name, reason in sorted(gaps.items()):
        if name not in first:
            errors.append(f"{name}: in docs/missing-citations.txt but not in docs/bibliography/first-gaps.txt; "
                          "the gap list only gets shorter")
        if name in found and not reason:
            errors.append(f"{name}: the gap line needs a reason after a tab")
    for key, entry in sorted(funcs.items()):
        base = key.split("::*")[0]
        exists = key in found or (key.endswith("::*") and any(f.startswith(base + "::") for f in found))
        if not exists:
            errors.append(f"{key}: no such public function in src/; remove or rename the entry")
        kind = entry.get("kind")
        if kind not in KINDS:
            errors.append(f"{key}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if not entry.get("of"):
                errors.append(f"{key}: same-as needs `of` = the plain function")
            continue
        parts = method_parts(entry)
        if parts is None:
            errors.append(f"{key}: method must be \"docs/methods/<module>.md#<heading>\"")
        elif parts[1] not in sections(root, parts[0]):
            errors.append(f"{key}: heading #{parts[1]} is missing in docs/methods/{parts[0]}.md; write the section")
        for ref in entry.get("refs", []):
            w = ref.get("work")
            if w not in works:
                errors.append(f"{key}: ref names work {w!r}, which is not in works.toml")
            read = ref.get("read")
            if read not in READS:
                errors.append(f"{key}: ref read must be direct, via or none")
            if ref.get("role") not in ROLES:
                errors.append(f"{key}: ref role must be one of {sorted(ROLES)}")
            if read == "via" and ref.get("via") not in works:
                errors.append(f"{key}: read via needs `via` = the key of the work that was read")
            if read in ("direct", "via") and ref.get("locator") in (None, "", "missing"):
                errors.append(f"{key}: a {read} ref to {w} needs a locator; write the page or equation you read")
    for key, work in sorted(works.items()):
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        for field in ("authors", "title", "year", "checked"):
            if field not in work:
                errors.append(f"work {key}: missing {field}")


def check_specs(root, works, funcs, errors):
    """A spec citation with `work: key` may not claim more than the register."""
    best: dict[str, int] = {}
    for entry in funcs.values():
        for ref in entry.get("refs", []):
            best[ref.get("work", "")] = max(best.get(ref.get("work", ""), 0), READS.get(ref.get("read"), 0))
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for chunk in re.split(r"^\s+- source:", text, flags=re.MULTILINE)[1:]:
            w = re.search(r"^\s+work:\s*(\S+)", chunk, re.MULTILINE)
            r = re.search(r"^\s+read:\s*(\w+)", chunk, re.MULTILINE)
            if not w:
                continue
            if w.group(1) not in works:
                errors.append(f"{path.name}: citation names work {w.group(1)}, which is not in works.toml")
            elif r and READS.get(r.group(1), 0) > best.get(w.group(1), 0):
                errors.append(f"{path.name}: citation of {w.group(1)} says read {r.group(1)}; "
                              "the register says less")


READ_WORDS = {"direct": "read directly", "via": "taken from another work that was read",
              "none": "not read"}


def author_text(work: dict) -> str:
    """Authors as text."""
    return "; ".join(work.get("authors", []))


def bib_text(works: dict) -> str:
    """The BibTeX file."""
    out = ["% Written by tools/bibliography.py --write from works.toml. Do not edit by hand.\n"]
    for key, w in sorted(works.items()):
        kind = {"paper": "article", "book": "book", "report": "techreport"}.get(w["kind"], "misc")
        fields = [("author", " and ".join(w.get("authors", []))), ("title", w.get("title", "")),
                  ("year", str(w.get("year", ""))), ("journal" if kind == "article" else "howpublished",
                  w.get("container", "")), ("volume", str(w.get("volume", ""))),
                  ("number", str(w.get("issue", ""))), ("pages", str(w.get("pages", ""))),
                  ("publisher", w.get("publisher", "")), ("doi", w.get("doi", "")), ("url", w.get("url", ""))]
        out.append(f"@{kind}{{{key},")
        out.extend(f"  {k} = {{{v}}}," for k, v in fields if v)
        out.append("}\n")
    return "\n".join(out)


def page_text(works: dict, funcs: dict, gaps: dict, found: dict) -> str:
    """docs/pages/bibliography.md."""
    out = ["# Sources and methods", "",
           "<!-- Written by tools/bibliography.py --write. Do not edit by hand. -->", "",
           "Each work below is listed with the functions that use it and with its read state.", ""]
    for key, w in sorted(works.items()):
        out += [f"## {key}", "", f"{author_text(w)} ({w.get('year')}). {w.get('title')}.", ""]
        users = []
        for fk, entry in sorted(funcs.items()):
            for ref in entry.get("refs", []):
                if ref.get("work") == key:
                    users.append(f"- `{fk}`: {ref.get('role')}, locator {ref.get('locator')}; "
                                 f"{READ_WORDS.get(ref.get('read'), '')}")
        out += users or ["- No function uses this work."]
        out += [f"- Checked: {w.get('checked')}", ""]
    out += ["## Gaps", ""]
    out += [f"- `{n}`: {r}" for n, r in sorted(gaps.items())] or ["- None."]
    out.append("")
    return "\n".join(out)


def counts(works, funcs, gaps, found, root):
    """Return (public functions covered, functions listed as gaps)."""
    total = len(found)
    gap = sum(1 for n in found if n in gaps)
    return total, gap


def refs_block(name: str, key: str, entry: dict, works: dict, gaps: dict, indent: str) -> list[str]:
    """The `# References` lines of one function."""
    lines = ["# References", ""]
    if entry.get("kind") == "same-as":
        lines.append(f"- Same method as `{entry.get('of')}`.")
    else:
        lines.append(f"- Method: {entry.get('method')}.")
    for ref in entry.get("refs", []):
        w = works.get(ref.get("work"), {})
        short = (w.get("authors") or ["?"])[0]
        lines.append(f"- {ref.get('work')} ({short}, {w.get('year')}): {ref.get('role')}, locator "
                     f"{ref.get('locator')}; {READ_WORDS.get(ref.get('read'), '')}.")
    if entry.get("note"):
        lines.append(f"- Note: {entry['note']}")
    if name in gaps:
        lines.append(f"- Gap: {gaps[name]}.")
    return [f"{indent}/// {x}".rstrip() for x in lines]


def rewrite_rust(text: str, wanted: dict[int, list[str]]) -> str:
    """Put each References block at the end of the doc block of the function on that line."""
    lines = text.split("\n")
    for number in sorted(wanted, reverse=True):
        i = number - 1
        j = i
        while j > 0 and lines[j - 1].lstrip().startswith("#["):
            j -= 1
        k = j
        while k > 0 and lines[k - 1].lstrip().startswith("///"):
            k -= 1
        block = lines[k:j]
        for idx, line in enumerate(block):
            if line.lstrip().startswith("/// # References"):
                block = block[:idx]
                break
        lines[k:j] = block + wanted[number]
    return "\n".join(lines)


def sources_line(key: str, entry: dict, gaps_name: bool) -> str:
    """The Sources line of functions.md."""
    if entry.get("kind") == "same-as":
        text = f"same method as `{entry.get('of')}`"
    else:
        refs = ", ".join(f"{r.get('work')} ({READ_WORDS.get(r.get('read'), '')})" for r in entry.get("refs", []))
        text = f"{entry.get('method')}" + (f"; {refs}" if refs else "")
    return f"- **Sources:** {text}" + ("; listed as a gap" if gaps_name else "") + "."


def outputs(root: pathlib.Path, modules: list[str]):
    """Compute every file that --write makes: {path: text}."""
    works, funcs, gaps, _ = load(root)
    found = scan(root, modules)
    out: dict[pathlib.Path, str] = {}
    out[root / "docs/bibliography/works.bib"] = bib_text(works)
    out[root / "docs/pages/bibliography.md"] = page_text(works, funcs, gaps, found)
    per_file: dict[str, dict[int, list[str]]] = {}
    for name, (mod, line) in found.items():
        hit = entry_for(name, funcs)
        if hit is None:
            continue
        path = root / "src" / f"{mod}.rs"
        indent = "    " if "::" in name else ""
        per_file.setdefault(mod, {})[line] = refs_block(name, hit[0], hit[1], works, gaps, indent)
    for mod, wanted in per_file.items():
        path = root / "src" / f"{mod}.rs"
        out[path] = rewrite_rust(path.read_text(encoding="utf-8"), wanted)
    fpath = root / "docs/pages/functions.md"
    if fpath.is_file():
        out[fpath] = rewrite_functions_page(fpath.read_text(encoding="utf-8"), funcs, gaps, found)
    rpath = root / "README.md"
    if rpath.is_file():
        total, gap = counts(works, funcs, gaps, found, root)
        line = (f"{README_START}Sources: {total - gap} of {total} public functions in the modules of the "
                f"register are complete, {gap} are listed as gaps; see "
                f"[the bibliography](docs/pages/bibliography.md).{README_END}")
        text = rpath.read_text(encoding="utf-8")
        if README_START in text:
            text = re.sub(re.escape(README_START) + ".*?" + re.escape(README_END), lambda _m: line, text, flags=re.S)
        else:
            text = text.replace("\n", f"\n\n{line}\n", 1) if text.count("\n") else text
        out[rpath] = text
    return out


def rewrite_functions_page(text: str, funcs: dict, gaps: dict, found: dict) -> str:
    """Put one Sources line into each function section of functions.md."""
    lines = [x for x in text.split("\n") if not x.startswith("- **Sources:**")]
    result: list[str] = []
    i = 0
    while i < len(lines):
        result.append(lines[i])
        m = re.match(r"### `(\w+)`", lines[i])
        if m:
            name = m.group(1)
            qualified = [n for n in found if n == name or n.endswith("::" + name)]
            hit = None
            if name in found:
                hit = entry_for(name, funcs)
                label = name
            elif len(qualified) == 1:
                hit = entry_for(qualified[0], funcs)
                label = qualified[0]
            if hit:
                j = i + 1
                while j < len(lines) and not lines[j].startswith("#") and lines[j].strip() != "":
                    j += 1
                result.extend(lines[i + 1:j])
                result.append(sources_line(hit[0], hit[1], label in gaps))
                i = j
                continue
        i += 1
    return "\n".join(result)


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = ap.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true")
    group.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(ROOT))
    ap.add_argument("--modules", default=MODULES)
    args = ap.parse_args(argv)
    root = pathlib.Path(args.root)
    modules = args.modules.split(",")
    if args.write:
        for path, text in outputs(root, modules).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                path.write_text(text, encoding="utf-8")
        print("bibliography: written")
        return 0
    errors: list[str] = []
    works, funcs, gaps, first = load(root)
    found = scan(root, modules)
    check_register(root, funcs, works, gaps, first, found, errors)
    check_specs(root, works, funcs, errors)
    for path, text in outputs(root, modules).items():
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(f"{path.relative_to(root)}: differs from what --write gives; run "
                          "python3 -I tools/bibliography.py --write")
    for e in errors:
        print(f"bibliography: {e}")
    if errors:
        return 1
    print(f"bibliography: ok ({len(found)} public functions)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
