"""Write php/src/declarations.h from the C header.

Usage: gen_php.py [--check]. With --check nothing is written and a difference is an error.
The output has no preprocessor line and no comment, and each type is declared one time.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_unitsglue.h"
OUT = ROOT / "php" / "src" / "declarations.h"
TYPEDEF = re.compile(r"^typedef struct (\w+) \{.*\} (\w+);$")
FUNCTION = re.compile(r"^[\w ]+?[ *]\**\s*rm_unitsglue_\w+\(.*\);$")


def declarations(header: str) -> str:
    """Return the typedef and function lines of the header, in order, each type one time."""
    seen: set[str] = set()
    lines: list[str] = []
    for raw in header.splitlines():
        line = raw.strip()
        found = TYPEDEF.match(line)
        if found:
            if found.group(1) != found.group(2) or found.group(2) in seen:
                message = "gen_php: bad or repeated type: " + line
                raise SystemExit(message)
            seen.add(found.group(2))
            lines.append(line)
        elif FUNCTION.match(line):
            lines.append(line)
    if not any("rm_unitsglue_" in line and "typedef" not in line for line in lines):
        message = "gen_php: the header has no function"
        raise SystemExit(message)
    return "\n".join(lines) + "\n"


def main() -> int:
    """Write the file, or with --check compare it; return the exit status."""
    text = declarations(HEADER.read_text(encoding="utf-8"))
    if "--check" in sys.argv[1:]:
        current = OUT.read_text(encoding="utf-8") if OUT.is_file() else None
        if current != text:
            print("gen_php: php/src/declarations.h is out of date; run tools/gen_php.py")
            return 1
        print("gen_php: php/src/declarations.h is current")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
