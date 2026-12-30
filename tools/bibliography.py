"""Check and write the bibliography register: python3 -I tools/bibliography.py (--check | --write).

Reads docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/missing-citations.txt,
docs/bibliography/first-gaps.txt and docs/methods/<module>.md. Checks them against the public
functions of src/ and writes works.bib, docs/pages/bibliography.md, the `# References` part of the
rustdoc of each function and the Sources lines of docs/pages/functions.md. works.bib and
docs/pages/bibliography.md are not in git: --check writes them and does not compare them.
Options: --root DIR (default: the repository) and --modules a,b (default: the register modules).
Python standard library only.
"""

from __future__ import annotations

import argparse
import dataclasses
import importlib.util
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = (
    "algebra,batch,convert,dimension,format,lookup,parse,rational,signature,uncertain,unit,"
    "whole_task"
)
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
DERIVED_MARKS = ("**Derivation.**", "**Definition.**")
READ_WORDS = {
    "direct": "read directly",
    "via": "taken from a work that was read",
    "none": "not read",
}
PUBLIC_FN = re.compile(r"pub (?:const )?fn (\w+)")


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
            head = re.match(r"impl(?:<[^>]*>)?\s+(\w+)", line)
            if head and " for " not in line:
                owner = head.group(1)
            elif line.startswith("}"):
                owner = None
            top = PUBLIC_FN.match(line)
            method = PUBLIC_FN.match(line[4:]) if line.startswith("    pub") else None
            if top:
                found[top.group(1)] = (mod, number)
            elif method and owner:
                found[f"{owner}::{method.group(1)}"] = (mod, number)
    return found


def slug(heading: str) -> str:
    """Make the anchor of a heading, in the style of GitHub."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.lower().replace("`", "")).strip().replace(" ", "-")


def sections(root: pathlib.Path, mod: str) -> dict[str, str]:
    """Return {anchor: body} of docs/methods/<mod>.md."""
    path = root / "docs" / "methods" / f"{mod}.md"
    out: dict[str, str] = {}
    if not path.is_file():
        return out
    anchor = None
    for line in path.read_text(encoding="utf-8").splitlines():
        head = re.match(r"#{2,4}\s+(.*)", line)
        if head:
            anchor = slug(head.group(1))
            out[anchor] = ""
        elif anchor is not None:
            out[anchor] += line + "\n"
    return out


def shown(root: pathlib.Path, rel: str) -> str:
    """Return the text of a joined file: the file, or else what tools/parts.py --show gives."""
    path = root / rel
    if path.is_file() or root != ROOT:
        return path.read_text(encoding="utf-8")
    spec = importlib.util.spec_from_file_location("parts", ROOT / "tools/parts.py")
    parts = importlib.util.module_from_spec(spec)  # type: ignore[arg-type]
    spec.loader.exec_module(parts)  # type: ignore[union-attr]
    return parts.joined(parts.here(), parts.text_of)[rel]


def read_lines(root: pathlib.Path, rel: str) -> list[str]:
    """Return the lines of a list file without comments and blank lines."""
    if root != ROOT and not (root / rel).is_file():
        return []
    lines = shown(root, rel).splitlines()
    return [x for x in lines if x.strip() and not x.startswith("#")]


@dataclasses.dataclass
class Register:
    """The register files and the public functions of src/."""

    root: pathlib.Path
    works: dict
    funcs: dict
    gaps: dict[str, str]
    first: set[str]
    found: dict[str, tuple[str, int]]

    @classmethod
    def load(cls, root: pathlib.Path, modules: list[str]) -> Register:
        """Read the files below `root`."""
        works = tomllib.loads(shown(root, "docs/bibliography/works.toml"))
        funcs = tomllib.loads(shown(root, "docs/bibliography/functions.toml"))
        gaps = {}
        for line in read_lines(root, "docs/missing-citations.txt"):
            name, _, reason = line.partition("\t")
            gaps[name.strip()] = reason.strip()
        first = {x.strip() for x in read_lines(root, "docs/bibliography/first-gaps.txt")}
        return cls(root, works, funcs, gaps, first, scan(root, modules))

    def entry_for(self, name: str) -> tuple[str, dict] | None:
        """Find the entry of a function: exact, or `Type::*`."""
        if name in self.funcs:
            return name, self.funcs[name]
        wild = name.split("::", 1)[0] + "::*"
        if "::" in name and wild in self.funcs:
            return wild, self.funcs[wild]
        return None

    def target(self, of: str) -> str:
        """Return the entry key of the plain function named by `of`."""
        if of in self.funcs or "::" not in of:
            return of
        return of.split("::", maxsplit=1)[0] + "::*"

    def complete(self, key: str, seen: tuple[str, ...] = ()) -> bool:
        """Tell whether the entry is complete (see docs/bibliography/README.md)."""
        entry = self.funcs.get(key)
        if entry is None or key in seen:
            return False
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(self.target(entry.get("of", "")), (*seen, key))
        if kind in ("definition", "derived"):
            parts = method_parts(entry)
            body = sections(self.root, parts[0]).get(parts[1], "") if parts else ""
            return any(mark in body for mark in DERIVED_MARKS)
        return any(
            r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
            for r in entry.get("refs", [])
        )


def method_parts(entry: dict) -> tuple[str, str] | None:
    """Split the `method` key into (module, anchor)."""
    hit = re.fullmatch(r"docs/methods/(\w+)\.md#([\w-]+)", entry.get("method", ""))
    return (hit.group(1), hit.group(2)) if hit else None


def check_coverage(reg: Register) -> list[str]:
    """Check each public function against the entries and the gap list."""
    errors = []
    for name, (mod, line) in sorted(reg.found.items()):
        hit = reg.entry_for(name)
        if hit is None:
            if name not in reg.gaps:
                errors.append(
                    f'src/{mod}.rs:{line}: {name} has no entry; add ["{name}"] to '
                    "docs/bibliography/functions.toml and write its method section, or list it in "
                    "docs/missing-citations.txt as name<TAB>reason"
                )
            continue
        done = reg.complete(hit[0])
        if done and name in reg.gaps:
            errors.append(f"{name}: complete but listed in docs/missing-citations.txt; remove it")
        if not done and name not in reg.gaps:
            errors.append(
                f"{name}: not complete; give it a ref with a locator and read direct or via, or a "
                "derivation in its method section, or add name<TAB>reason to "
                "docs/missing-citations.txt"
            )
    for name, reason in sorted(reg.gaps.items()):
        if name not in reg.first:
            errors.append(
                f"{name}: in docs/missing-citations.txt but not in "
                "docs/bibliography/first-gaps.txt; the gap list only gets shorter"
            )
        if name in reg.found and not reason:
            errors.append(f"{name}: the gap line needs a reason after a tab")
    return errors


def check_entry_names(reg: Register) -> list[str]:
    """Check that each entry names a public function of src/."""
    errors = []
    for key in sorted(reg.funcs):
        base = key.split("::*")[0] + "::"
        wild = key.endswith("::*") and any(f.startswith(base) for f in reg.found)
        if key not in reg.found and not wild:
            errors.append(f"{key}: no such public function in src/; remove or rename the entry")
    return errors


def check_ref(key: str, ref: dict, reg: Register) -> list[str]:
    """Check one ref of an entry."""
    errors = []
    work, read = ref.get("work"), ref.get("read")
    if work not in reg.works:
        errors.append(f"{key}: ref names work {work!r}, which is not in works.toml")
    if read not in READS:
        errors.append(f"{key}: ref read must be direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{key}: ref role must be one of {sorted(ROLES)}")
    if read == "via" and ref.get("via") not in reg.works:
        errors.append(f"{key}: read via needs `via` = the key of the work that was read")
    if read in ("direct", "via") and ref.get("locator") in (None, "", "missing"):
        errors.append(f"{key}: a {read} ref to {work} needs a locator; write the page you read")
    return errors


def check_entries(reg: Register) -> list[str]:
    """Check kind, method heading and refs of each entry."""
    errors = []
    for key, entry in sorted(reg.funcs.items()):
        kind = entry.get("kind")
        if kind not in KINDS:
            errors.append(f"{key}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if not entry.get("of"):
                errors.append(f"{key}: same-as needs `of` = the plain function")
            continue
        parts = method_parts(entry)
        if parts is None:
            errors.append(f'{key}: method must be "docs/methods/<module>.md#<heading>"')
        elif parts[1] not in sections(reg.root, parts[0]):
            errors.append(f"{key}: heading #{parts[1]} is missing in docs/methods/{parts[0]}.md")
        for ref in entry.get("refs", []):
            errors.extend(check_ref(key, ref, reg))
    return errors


def check_works(reg: Register) -> list[str]:
    """Check the fields of each work."""
    errors = []
    for key, work in sorted(reg.works.items()):
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        errors.extend(
            f"work {key}: missing {field}"
            for field in ("authors", "title", "year", "checked")
            if field not in work
        )
    return errors


def check_specs(reg: Register) -> list[str]:
    """Check that a spec citation with `work: key` says no more than the register."""
    best: dict[str, int] = {}
    for entry in reg.funcs.values():
        for ref in entry.get("refs", []):
            work = ref.get("work", "")
            best[work] = max(best.get(work, 0), READS.get(ref.get("read"), 0))
    errors = []
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for chunk in re.split(r"^\s+- source:", text, flags=re.MULTILINE)[1:]:
            work = re.search(r"^\s+work:\s*(\S+)", chunk, re.MULTILINE)
            read = re.search(r"^\s+read:\s*(\w+)", chunk, re.MULTILINE)
            if not work:
                continue
            key = work.group(1)
            if key not in reg.works:
                errors.append(f"{path.name}: citation names work {key}, not in works.toml")
            elif read and READS.get(read.group(1), 0) > best.get(key, 0):
                errors.append(
                    f"{path.name}: citation of {key} says read {read.group(1)}; "
                    "the register says less"
                )
    return errors


def bib_text(works: dict) -> str:
    """Return the BibTeX file."""
    out = ["% Written by tools/bibliography.py --write from works.toml. Do not edit by hand.\n"]
    for key, work in sorted(works.items()):
        kind = {"paper": "article", "book": "book", "report": "techreport"}.get(
            work["kind"], "misc"
        )
        fields = [
            ("author", " and ".join(work.get("authors", []))),
            ("title", work.get("title", "")),
            ("year", str(work.get("year", ""))),
            ("journal" if kind == "article" else "howpublished", work.get("container", "")),
            ("volume", str(work.get("volume", ""))),
            ("number", str(work.get("issue", ""))),
            ("pages", str(work.get("pages", ""))),
            ("publisher", work.get("publisher", "")),
            ("doi", work.get("doi", "")),
            ("url", work.get("url", "")),
        ]
        out.append(f"@{kind}{{{key},")
        out.extend(f"  {k} = {{{v}}}," for k, v in fields if v)
        out.append("}\n")
    return "\n".join(out)


def page_text(reg: Register) -> str:
    """Return docs/pages/bibliography.md."""
    out = [
        "# Sources and methods",
        "",
        "<!-- Written by tools/bibliography.py --write. Do not edit by hand. -->",
        "",
        "Each work below is listed with the functions that use it and with its read state.",
        "",
    ]
    for key, work in sorted(reg.works.items()):
        authors = "; ".join(work.get("authors", []))
        out += [f"## {key}", "", f"{authors} ({work.get('year')}). {work.get('title')}.", ""]
        users = [
            f"- `{fk}`: {ref.get('role')}, locator {ref.get('locator')}; "
            f"{READ_WORDS.get(ref.get('read'), '')}"
            for fk, entry in sorted(reg.funcs.items())
            for ref in entry.get("refs", [])
            if ref.get("work") == key
        ]
        out += users or ["- No function uses this work."]
        out += [f"- Checked: {work.get('checked')}", ""]
    out += ["## Gaps", ""]
    out += [f"- `{n}`: {r}" for n, r in sorted(reg.gaps.items())] or ["- None."]
    out.append("")
    return "\n".join(out)


def refs_block(name: str, entry: dict, reg: Register, indent: str) -> list[str]:
    """Return the `# References` lines of one function."""
    lines = ["# References", ""]
    if entry.get("kind") == "same-as":
        lines.append(f"- Same method as `{entry.get('of')}`.")
    else:
        lines.append(f"- Method: `{entry.get('method')}`.")
    for ref in entry.get("refs", []):
        work = reg.works.get(ref.get("work"), {})
        short = (work.get("authors") or ["?"])[0]
        read = READ_WORDS.get(ref.get("read"), "")
        lines.append(
            f"- {ref.get('work')} ({short}, {work.get('year')}): {ref.get('role')}, "
            f"locator {ref.get('locator')}; {read}."
        )
    if entry.get("note"):
        lines.append(f"- Note: {entry['note']}")
    if name in reg.gaps:
        lines.append(f"- Gap: {reg.gaps[name]}.")
    return [f"{indent}/// {x}".rstrip() for x in lines]


def rewrite_rust(text: str, wanted: dict[int, list[str]]) -> str:
    """Put each References block at the end of the doc block of the function on that line."""
    lines = text.split("\n")
    for number in sorted(wanted, reverse=True):
        end = number - 1
        while end > 0 and lines[end - 1].lstrip().startswith("#["):
            end -= 1
        start = end
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        block = lines[start:end]
        for idx, line in enumerate(block):
            if line.lstrip().startswith("/// # References"):
                block = block[:idx]
                break
        lines[start:end] = block + wanted[number]
    return "\n".join(lines)


def sources_line(entry: dict, *, gap: bool) -> str:
    """Return the Sources line of one function for functions.md."""
    if entry.get("kind") == "same-as":
        text = f"same method as `{entry.get('of')}`"
    else:
        refs = ", ".join(
            f"{r.get('work')} ({READ_WORDS.get(r.get('read'), '')})" for r in entry.get("refs", [])
        )
        text = str(entry.get("method")) + (f"; {refs}" if refs else "")
    return f"- **Sources:** {text}" + ("; listed as a gap" if gap else "") + "."


def c_sources(root: pathlib.Path) -> dict[str, str]:
    """Return {C function name: Sources text} from docs/bibliography/c-functions.toml."""
    path = root / "docs" / "bibliography" / "c-functions.toml"
    if not path.is_file():
        return {}
    table = tomllib.loads(path.read_text(encoding="utf-8"))
    return {k: str(v.get("sources", "")) for k, v in table.items()}


def rewrite_page(text: str, reg: Register) -> str:
    """Put one Sources line into each function section of functions.md."""
    lines = [x for x in text.split("\n") if not x.startswith("- **Sources:**")]
    result: list[str] = []
    i = 0
    while i < len(lines):
        result.append(lines[i])
        head = re.match(r"### `(\w+)`", lines[i])
        i += 1
        if not head:
            continue
        name = head.group(1)
        options = [n for n in reg.found if n == name or n.endswith("::" + name)]
        label = name if name in reg.found else (options[0] if len(options) == 1 else "")
        hit = reg.entry_for(label) if label else None
        c_text = c_sources(reg.root).get(name)
        if c_text and not hit:
            while i < len(lines) and not lines[i].startswith("#") and lines[i].strip():
                result.append(lines[i])
                i += 1
            result.append(f"- **Sources:** {c_text}")
        elif hit:
            while i < len(lines) and not lines[i].startswith("#") and lines[i].strip():
                result.append(lines[i])
                i += 1
            result.append(sources_line(hit[1], gap=label in reg.gaps))
    return "\n".join(result)


def made(reg: Register) -> dict[pathlib.Path, str]:
    """Compute the files that are not in git: they are written and never compared."""
    return {
        reg.root / "docs/bibliography/works.bib": bib_text(reg.works),
        reg.root / "docs/pages/bibliography.md": page_text(reg),
    }


def put(files: dict[pathlib.Path, str], *, always: bool) -> None:
    """Write the files that differ; a missing folder is made."""
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        if always or not path.is_file() or path.read_text(encoding="utf-8") != text:
            path.write_text(text, encoding="utf-8")


def outputs(reg: Register) -> dict[pathlib.Path, str]:
    """Compute every file in git that --write makes."""
    root = reg.root
    out: dict[pathlib.Path, str] = {}
    wanted: dict[str, dict[int, list[str]]] = {}
    for name, (mod, line) in reg.found.items():
        hit = reg.entry_for(name)
        if hit is not None:
            indent = "    " if "::" in name else ""
            wanted.setdefault(mod, {})[line] = refs_block(name, hit[1], reg, indent)
    for mod, lines in wanted.items():
        path = root / "src" / f"{mod}.rs"
        out[path] = rewrite_rust(path.read_text(encoding="utf-8"), lines)
    path = root / "docs/pages/functions.md"
    if path.is_file():
        out[path] = rewrite_page(path.read_text(encoding="utf-8"), reg)
    return out


def run_check(reg: Register) -> int:
    """Print the failures of --check and return the exit code."""
    put(made(reg), always=False)
    errors = [
        *check_coverage(reg),
        *check_entry_names(reg),
        *check_entries(reg),
        *check_works(reg),
        *check_specs(reg),
    ]
    for path, text in outputs(reg).items():
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(
                f"{path.relative_to(reg.root)}: differs from what --write gives; "
                "run python3 -I tools/bibliography.py --write"
            )
    for error in errors:
        print(f"bibliography: {error}")
    if not errors:
        print(f"bibliography: ok ({len(reg.found)} public functions)")
    return 1 if errors else 0


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    parser = argparse.ArgumentParser(description=(__doc__ or "bibliography").splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true")
    group.add_argument("--write", action="store_true")
    parser.add_argument("--root", default=str(ROOT))
    parser.add_argument("--modules", default=MODULES)
    args = parser.parse_args(argv)
    reg = Register.load(pathlib.Path(args.root), args.modules.split(","))
    if args.check:
        return run_check(reg)
    put(made(reg) | outputs(reg), always=False)
    print("bibliography: written")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
