"""Check the npm publish workflow (standard library only, no network).

Rules:
  1. A step that runs `npm publish` without `--dry-run` runs only on a tag npm-v*.
  2. A job that publishes has `environment: npm`.
  3. The push tag pattern is `npm-v*` (no `v*`).
  4. A tag/version check names npm-v and wasm/js/package.json.
  5. Every uses: line pins an action by a 40-character commit sha.
  6. The workflow has a workflow_dispatch trigger.

Usage:
  python3 -I tools/check_npm_workflow.py FILE   check one workflow file
  python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys
import tempfile

USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_START = re.compile(r"^      - ")
PUBLISH = "npm publish"
TAG_GUARD = "github.ref_type == 'tag'"
NPM_TAG_GUARD = "startsWith(github.ref_name, 'npm-v')"


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings (file:line: message) for one workflow text."""
    errors: list[str] = []
    lines = text.splitlines()
    has_dispatch = any(re.match(r"^  workflow_dispatch:\s*$", line) for line in lines)
    if not has_dispatch:
        errors.append(f"{name}:1: workflow_dispatch trigger is missing")
    tags = [line for line in lines if re.search(r"tags:\s*\[", line)]
    if not tags or not any("'npm-v*'" in line for line in tags):
        errors.append(f"{name}:1: tag pattern is not npm-v* (push tags must be ['npm-v*'])")
    for number, line in enumerate(lines, 1):
        if re.search(r"tags:\s*\[", line) and "'npm-v*'" not in line:
            errors.append(f"{name}:{number}: tag pattern is not npm-v*: {line.strip()}")
        match = USES.match(line)
        if match and "@" in match.group(1):
            ref = match.group(1).split("@", 1)[1]
            if not FULL_SHA.match(ref):
                errors.append(
                    f"{name}:{number}: action is not pinned by a 40-character sha: {line.strip()}"
                )
    errors.extend(_check_publish_steps(name, lines))
    if not any(
        "npm-v" in line and "package.json" in text_block(lines, n)
        for n, line in enumerate(lines)
    ):
        errors.append(f"{name}:1: tag/version check is missing (npm-v plus wasm/js/package.json)")
    return errors


def text_block(lines: list[str], index: int) -> str:
    """Return the text of the step that holds line `index` (up to the next step or job)."""
    start = index
    while start > 0 and not STEP_START.match(lines[start]) and not JOB.match(lines[start]):
        start -= 1
    end = index + 1
    while end < len(lines) and not STEP_START.match(lines[end]) and not JOB.match(lines[end]):
        end += 1
    return "\n".join(lines[start:end])


def _check_publish_steps(name: str, lines: list[str]) -> list[str]:
    errors: list[str] = []
    job_of: dict[int, str] = {}
    job_env: dict[str, bool] = {}
    job_if: dict[str, str] = {}
    current = ""
    for number, line in enumerate(lines):
        job = JOB.match(line)
        if job:
            current = job.group(1)
            job_env.setdefault(current, False)
            job_if.setdefault(current, "")
        if current and re.match(r"^    environment:\s*npm\s*$", line):
            job_env[current] = True
        if current and re.match(r"^    if:", line):
            job_if[current] = line
        job_of[number] = current
    for number, line in enumerate(lines):
        if PUBLISH not in line or "--dry-run" in line or line.lstrip().startswith("#"):
            continue
        # The guard may sit on the step or on its job.
        block = text_block(lines, number) + "\n" + job_if.get(job_of[number], "")
        if TAG_GUARD not in block or NPM_TAG_GUARD not in block:
            errors.append(
                f"{name}:{number + 1}: npm publish can run on workflow_dispatch "
                f"(its step needs {TAG_GUARD} and {NPM_TAG_GUARD})"
            )
        if not job_env.get(job_of[number], False):
            errors.append(f"{name}:{number + 1}: the publish job has no environment: npm")
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag check
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          test "$GITHUB_REF_NAME" = "npm-v$version" || exit 1
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: test
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Check the good file and one bad file for each rule; each bad file must fail."""
    cases = {
        "good": (GOOD, False),
        "dispatch-publish": (
            GOOD.replace(
                "        run: npm publish --provenance --access public",
                "        run: npm publish --access public",
            ).replace(
                "  publish:\n    needs: test\n    if: github.ref_type == 'tag' "
                "&& startsWith(github.ref_name, 'npm-v')\n",
                "  publish:\n    needs: test\n",
            ),
            True,
        ),
        "no-environment": (GOOD.replace("    environment: npm\n", ""), True),
        "tag-pattern": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), True),
        "no-version-check": (
            GOOD.replace("npm-v$version", "x$version").replace(
                "wasm/js/package.json", "other.json"
            ),
            True,
        ),
        "short-sha": (GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "11bd719"), True),
    }
    failures = 0
    with tempfile.TemporaryDirectory() as folder:
        for case, (text, should_fail) in cases.items():
            path = pathlib.Path(folder) / f"{case}.yml"
            path.write_text(text, encoding="utf-8")
            errors = check_text(str(path), text)
            if bool(errors) != should_fail:
                expected = "failures" if should_fail else "no failure"
                print(f"self-test {case}: expected {expected}, got {errors}")
                failures += 1
            elif should_fail and not any(f"{path}:" in error for error in errors):
                print(f"self-test {case}: a failure does not name file and line: {errors}")
                failures += 1
    if failures:
        return 1
    print("self-test: each rule fails and the good file passes")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one file."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print(__doc__)
        return 2
    path = pathlib.Path(argv[0])
    errors = check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
