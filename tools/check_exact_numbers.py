# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Check Rust decimal literals with exact arithmetic and no third-party dependencies."""

import argparse
import re
import sys
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r"(?P<block>/\*)|(?P<comment>//[^\n]*)|(?P<raw>(?:br|cr|r)\#*\")"
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r"|(?P<base>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu][0-9]+|usize|isize)?)"
    r"|(?P<number>[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?_*[0-9][0-9_]*)?(?:f32|f64|[iu][0-9]+|usize|isize)?)"
    r"|(?P<word>[^\W\d]\w*)"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?\s*:(.*)$")
END_MARK = re.compile(r"^(cited|exact-ok)-end\s*$")


@dataclass(frozen=True)
class Item:
    """A decimal literal or line comment with its source line."""

    kind: str
    text: str
    line: int


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth, position = 1, start + 2
    while depth and position < len(text):
        if text.startswith("/*", position):
            depth += 1
            position += 2
        elif text.startswith("*/", position):
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def raw_end(text: str, start: int, opening: str) -> int:
    """Find a raw string's closing quote and matching number of hashes."""
    closing = '"' + "#" * opening.count("#")
    position = text.find(closing, start + len(opening))
    return len(text) if position < 0 else position + len(closing)


def is_decimal(token: str) -> bool:
    """Distinguish floats from integers, including suffixed floats."""
    return (
        "." in token
        or re.search(r"[eE][+-]?_*[0-9]", token) is not None
        or token.endswith(("f32", "f64"))
    )


def is_tuple_field(masked: list[str], start: int) -> bool:
    """Recognize a field dot across whitespace and comments, excluding range dots."""
    position = start - 1
    while position >= 0 and masked[position].isspace():
        position -= 1
    return (
        position >= 0 and masked[position] == "." and (position == 0 or masked[position - 1] != ".")
    )


def scan(text: str) -> tuple[str, list[Item]]:
    """Mask comments and quoted text, retaining newlines and relevant tokens."""
    masked = list(text)
    items: list[Item] = []
    position, line = 0, 1
    while match := TOKEN.search(text, position):
        start, end = match.span()
        line += text.count("\n", position, start)
        kind, token = match.lastgroup, match.group()
        if kind == "block":
            end = block_end(text, start)
        elif kind == "raw":
            end = raw_end(text, start, token)
        if kind in {"block", "raw", "string", "char", "comment"}:
            masked[start:end] = ["\n" if c == "\n" else " " for c in text[start:end]]
        if kind == "comment":
            items.append(Item(kind, token[2:].strip(), line))
        elif kind == "number" and is_decimal(token) and not is_tuple_field(masked, start):
            items.append(Item(kind, token, line))
        line += text.count("\n", start, end)
        position = end
    return "".join(masked), items


def exact_value(literal: str) -> bool:
    """Accept precisely the decimal rationals with a power-of-two denominator."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def update_mark(comment: str, active: set[str]) -> tuple[bool, str | None]:
    """Validate a comment mark and update its block state."""
    if end := END_MARK.fullmatch(comment):
        active.discard(end[1])
        return False, None
    if not (match := MARK.fullmatch(comment)):
        return False, None
    name, action, reason = match.groups()
    if not reason.strip():
        return False, f"mark {name}{action or ''}: requires text"
    if action == "-end":
        active.discard(name)
        return False, None
    if action == "-begin":
        active.add(name)
        return False, None
    return True, None


def line_errors(items: list[Item], active: set[str], where: str, line: int) -> list[str]:
    """Apply comment marks to the literals on one source line."""
    errors: list[str] = []
    marked = False
    for item in items:
        if item.kind == "comment":
            allowed, error = update_mark(item.text, active)
            marked |= allowed
            if error:
                errors.append(f"{where}:{line}: {error}")
    if not marked and not active:
        errors.extend(
            f"{where}:{line}: literal {item.text} is not exact; use a fraction or mark"
            for item in items
            if item.kind == "number" and not exact_value(item.text)
        )
    return errors


def check_text(text: str, where: str) -> list[str]:
    """Check source before a standalone test-module attribute."""
    masked, items = scan(text)
    cutoff = next(
        (i for i, line in enumerate(masked.splitlines(), 1) if line.strip() == "#[cfg(test)]"),
        len(masked.splitlines()) + 1,
    )
    by_line: dict[int, list[Item]] = {}
    for item in items:
        if item.line < cutoff:
            by_line.setdefault(item.line, []).append(item)
    active: set[str] = set()
    errors: list[str] = []
    for line, line_items in by_line.items():
        errors.extend(line_errors(line_items, active, where, line))
    return errors


def passing_cases() -> tuple[str, ...]:
    """Provide every required passing lexical form and boundary cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000; 0usize; 1_isize",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5; 1e_3; 0.1e_1",
        "pair . /* nested /* 0.1 */ */ 0.1; pair. 1.0",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        r"'x'; '\n'; '\u{30}'; b'0'; 2.0",
        'br##"0.1 " /* 0.2 */"##; c"0.1"; b"0.3"',
        '"escaped \\"0.1"; 4.0',
        "1..=2; 1..2.5; 1_u32; 0xff_u64; 1.; 1.e3",
    )


def failing_cases() -> tuple[str, ...]:
    """Provide every required rejection and cases that must not hide later literals."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "1e-_7",
        '"0.1"; 0.2',
        'r###"0.1"###; 0.2',
        "/* outer /* inner */ end */\n0.1",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula\n0.2\n// exact-ok-end\n0.1",
        'r#"#[cfg(test)]"#;\n0.1',
        "/*\n#[cfg(test)]\n*/\n0.1",
        "fn f<'a>(x: &'a f64) { 0.1; }",
        "0xFF; 0b1; 0o7; 0.1",
        "1..0.1",
        "0.1; // cited:   ",
        "// exact-ok-begin:  ",
        "// cited:",
        "// exact-ok:",
        "// cited-end:",
        "// exact-ok-end:",
    )


def self_test() -> None:
    """Check all lexical forms in memory, with exact error locations and messages."""
    for text in passing_cases():
        assert not check_text(text, "case.rs"), (text, check_text(text, "case.rs"))
    for text in failing_cases():
        assert check_text(text, "case.rs"), text
    assert check_text("fn f() {\n 0.3333333333333333;\n}", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    assert not check_text("fn f() {\n 1.0 / 3.0;\n}", "case.rs")
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Read relative scope paths and check each existing file, failing closed on I/O errors."""
    errors: list[str] = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if Path(name).is_absolute() or ".." in Path(name).parts:
            errors.append(f"{name}: scope path must be relative to the repository")
        elif not path.is_file():
            errors.append(f"{name}: scope path is not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or check the repository's listed Rust files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except (OSError, UnicodeError, ValueError) as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
