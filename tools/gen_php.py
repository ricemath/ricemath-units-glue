"""Write php/src/declarations.h from the C header: gen_php.py [--check]."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_unitsglue.h"
OUT = ROOT / "php/src/declarations.h"


def declarations(text: str) -> str:
    """Return the type and function declarations of the header, with no comment and no macro."""
    body = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = []
    for raw in body.split("\n"):
        line = raw.strip()
        if not line or line.startswith(("#", "extern")) or line == "}":
            continue
        lines.append(line)
    return "\n".join(lines) + "\n"


def check_types(result: str) -> list[str]:
    """Return the faults: a type that is defined two times, or no function."""
    names = re.findall(r"^typedef struct \w+ \{.*\} (\w+);$", result, re.MULTILINE)
    twice = sorted(n for n in set(names) if names.count(n) > 1)
    faults = [f"type {n} is defined more than one time" for n in twice]
    if not re.search(r"\brm_unitsglue_\w+\(", result):
        faults.append("no function in the header")
    return faults


def main() -> int:
    """Write the file, or with --check compare it; return the exit status."""
    result = declarations(HEADER.read_text(encoding="utf-8"))
    faults = check_types(result)
    if faults:
        print("gen_php: " + "; ".join(faults))
        return 1
    if "--check" in sys.argv[1:]:
        if not OUT.is_file() or OUT.read_text(encoding="utf-8") != result:
            print("gen_php: php/src/declarations.h is not the output of tools/gen_php.py")
            return 1
        print("gen_php: php/src/declarations.h is current")
        return 0
    OUT.write_text(result, encoding="utf-8")
    print("gen_php: wrote php/src/declarations.h")
    return 0


if __name__ == "__main__":
    sys.exit(main())
