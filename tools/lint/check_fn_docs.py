"""Check public function rustdoc sections using only the standard library."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
# Tokenize comments and literals before looking for declarations in executable text.
TOKENS = re.compile(
    r"(?P<doc>///(?!/)[^\n]*)|//[^\n]*|/\*.*?\*/|"
    r'r(?P<hashes>\#*)".*?"(?P=hashes)|"(?:\\.|[^"\\])*"|'
    r"'(?:\\.|[^'\\\n])'|#\[(?:[^\[\]]|\[[^\[\]]*\])*\]",
    re.DOTALL,
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)\b")


def sections(docs: str) -> set[str]:
    """Read level-one headings outside fenced example blocks."""
    headings = set()
    fence = ""
    for line in docs.splitlines():
        text = line.strip()
        if text.startswith(("```", "~~~")):
            marker = text[:3]
            fence = "" if fence == marker else fence or marker
        elif not fence and text.startswith("# "):
            headings.add(text[2:].strip())
    return headings


def returns_result(signature: str) -> bool:
    """Find the return arrow outside generic parameters and function arguments."""
    depth = 0
    for token in re.finditer(r"->|[<>(){}\[\];]", signature):
        value = token.group()
        if depth == 0 and value in {"{", ";", "->"}:
            returned = re.match(r"\s*(?:\w+::)*Result\s*<", signature[token.end() :])
            return value == "->" and bool(returned)
        if value in {"<", "(", "[", "{"}:
            depth += 1
        elif value in {">", ")", "]", "}"}:
            depth -= 1
    return False


def check_source(path: pathlib.Path, source: str) -> list[str]:
    """Return file:line diagnostics for declarations missing required sections."""
    docs = {}
    masked = list(source)
    for token in TOKENS.finditer(source):
        if token.lastgroup == "doc":
            docs[source.count("\n", 0, token.start())] = token.group()[3:]
        masked[token.start() : token.end()] = ["\n" if c == "\n" else " " for c in token.group()]
    code = "".join(masked)
    lines = code.splitlines()
    faults = []
    for function in FUNCTION.finditer(code):
        line = code.count("\n", 0, function.start())
        preceding = []
        cursor = line - 1
        while cursor >= 0:
            if cursor in docs:
                preceding.append(docs[cursor])
            elif lines[cursor].strip() and not lines[cursor].lstrip().startswith("#["):
                break
            cursor -= 1
        headings = sections("\n".join(reversed(preceding)))
        required = ["Usage", "Examples", "See also"]
        if returns_result(code[function.end() :]):
            required.append("Errors")
        missing = [heading for heading in required if heading not in headings]
        if missing:
            faults.append(f"{path}:{line + 1}: {function.group(1)}: missing " + ", ".join(missing))
    return faults


def main() -> int:
    """Check all Rust sources in deterministic path order."""
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit documentation from their plain functions.
        if "generated" not in path.relative_to(ROOT / "src").parts:
            faults.extend(check_source(path.relative_to(ROOT), path.read_text(encoding="utf-8")))
    print("\n".join(faults) if faults else "public function docs: OK")
    return int(bool(faults))


if __name__ == "__main__":
    sys.exit(main())
