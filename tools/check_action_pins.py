"""Gate check: workflow action pins. Offline; never calls the network.

Fails when a workflow pins pypa/gh-action-pypi-publish to the known-bad commit,
or when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
Usage: check_action_pins.py [--self-test] [workflow files...]
"""

import re
import sys
import tempfile
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
BAD_PIN_RE = re.compile(r"pypa/gh-action-pypi-publish@" + BAD_PYPI_PIN)
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s+([A-Za-z0-9._-]+/[A-Za-z0-9._/-]+)@(\S+)")
SHA_RE = re.compile(r"^[0-9a-f]{40}$")


def check_text(name, text):
    """Return a list of problem messages, each naming the file and line."""
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PIN_RE.search(line):
            problems.append(
                f"{name}:{number}: pins pypa/gh-action-pypi-publish to a commit that does not exist: {line.strip()}"
            )
            continue
        match = USES_RE.match(line)
        if match and not SHA_RE.match(match.group(2)):
            problems.append(
                f"{name}:{number}: uses ref is not a 40-character lowercase hex commit: {line.strip()}"
            )
    return problems


def self_test():
    good = (
        "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
        "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n"
    )
    bad_pin = "      - uses: pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3\n"
    short_sha = "      - uses: actions/checkout@11bd719 # v4.2.2\n"
    cases = [
        ("bad pin", bad_pin, True),
        ("short sha", short_sha, True),
        ("correct file", good, False),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        for label, text, should_fail in cases:
            path = Path(tmp) / "wf.yml"
            path.write_text(text, encoding="utf-8")
            problems = check_text(str(path), path.read_text(encoding="utf-8"))
            if bool(problems) != should_fail:
                raise SystemExit(f"check_action_pins self-test failed: {label}: {problems}")
            if should_fail and not any(p.startswith(f"{path}:1:") for p in problems):
                raise SystemExit(f"check_action_pins self-test failed: {label} does not name line 1")
    print("check_action_pins self-test: bad pin, short sha and correct file behave as expected")


def main(argv):
    if argv == ["--self-test"]:
        self_test()
        return 0
    files = argv or sorted(str(p) for p in Path(".github/workflows").glob("*.yml"))
    problems = []
    for name in files:
        problems.extend(check_text(name, Path(name).read_text(encoding="utf-8")))
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(f"action pins: {len(files)} workflow files checked")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
