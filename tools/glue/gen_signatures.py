"""Write the spec-signature table of ricemath-units-glue.

Run from the repository root (needs PyYAML and mpmath; the gate does not run it):
    nice -n 10 python3 -I tools/glue/gen_signatures.py --source <dir> [--source <dir> ...]

Each source is the root of a ricemath crate checkout. The script reads its Cargo.toml (the
package name), the commit id of its checkout (`.git/HEAD`) and its `spec/` files, and takes only
what the specs state: for each function, each variant, each input and output with a stated
`unit`. The stated unit text is put into the grammar of this crate by one rule (a symbol directly
followed by digits gets a `^`: `ft3` is `ft^3`), parsed by the oracle (tools/oracle/formulas.py)
and written as an exact unit. A spec without stated units adds no row; the script counts it.

Output: tools/glue/signatures.tsv (the extracted rows) and src/generated/signatures.rs (the static
table `ARGUMENTS`, sorted by crate, function, variant, role and the order of the spec).
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import sys

import yaml

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "oracle"))

import formulas as fo
import rustgen as rg

ROOT = pathlib.Path(__file__).resolve().parents[2]

VERSION = "1.0"


def package_name(src: pathlib.Path) -> str:
    """Return the `name` of the [package] table of Cargo.toml."""
    text = (src / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', text, re.MULTILINE | re.DOTALL)
    if m is None:
        raise ValueError(src)
    return m.group(1)


def commit_of(src: pathlib.Path) -> str:
    """Read the commit id of the checkout from .git without a git command."""
    git = src / ".git"
    head = (git / "HEAD").read_text(encoding="utf-8").strip()
    if not head.startswith("ref: "):
        return head
    ref = head[5:]
    path = git / ref
    if path.is_file():
        return path.read_text(encoding="utf-8").strip()
    for line in (git / "packed-refs").read_text(encoding="utf-8").splitlines():
        if line.endswith(" " + ref):
            return line.split()[0]
    raise ValueError(src)


def normalize(stated: str) -> str:
    """Put the stated unit text in the grammar of this crate: `ft3` -> `ft^3`."""
    return re.sub(r"([A-Za-z_])(\d+)", r"\1^\2", str(stated))


def rows_of(src: pathlib.Path) -> tuple[list[list[str]], int, int]:
    """Return one crate's rows, spec file count and count of specs without a stated unit."""
    krate = package_name(src)
    rows = []
    specs = sorted((src / "spec").rglob("*.yaml"))
    silent = 0
    for spec in specs:
        doc = yaml.safe_load(spec.read_text(encoding="utf-8"))
        function = str(doc.get("id", doc.get("name", spec.stem))).split(".")[-1]
        variants = doc.get("variants")
        found = 0
        if isinstance(variants, dict):
            for variant, body in variants.items():
                for role in ("inputs", "outputs"):
                    for order, arg in enumerate((body or {}).get(role) or []):
                        if "unit" not in arg:
                            continue
                        found += 1
                        rows.append([krate, function, str(variant), role[:-1], f"{order:02d}",
                                     str(arg["name"]), str(arg["unit"]), normalize(arg["unit"])])
        if found == 0:
            silent += 1
    return rows, len(specs), silent


def q(s: str) -> str:
    """Return a Rust string literal."""
    return json.dumps(s)


def main() -> int:
    """Read every source and write the two outputs."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", action="append", required=True)
    args = ap.parse_args()
    rows: list[list[str]] = []
    notes = []
    for s in args.source:
        src = pathlib.Path(s).resolve()
        got, n, silent = rows_of(src)
        rows += got
        notes.append(f"{package_name(src)} {commit_of(src)}: {n} spec files, {silent} state no "
                     f"unit, {len(got)} rows")
    rows.sort(key=lambda r: (r[0], r[1], r[2], r[3] != "input", r[4]))
    units = []
    for r in rows:
        try:
            units.append(fo.parse_unit(r[7]))
        except fo.OracleError as e:
            print(f"gen_signatures: {r}: {e.code}", file=sys.stderr)
            return 1
    head = [f"# generator: tools/glue/gen_signatures.py {VERSION}", *[f"# {n}" for n in notes]]
    cols = "crate\tfunction\tvariant\trole\torder\targument\tstated\texpression"
    tsv = "\n".join([*head, cols, *["\t".join(r) for r in rows]]) + "\n"
    (ROOT / "tools" / "glue" / "signatures.tsv").write_text(tsv, encoding="utf-8")
    items = []
    for r, u in zip(rows, units, strict=True):
        role = "Role::Input" if r[3] == "input" else "Role::Output"
        items.append(
            f"    Argument {{ krate: {q(r[0])}, function: {q(r[1])}, variant: {q(r[2])}, "
            f"role: {role}, name: {q(r[5])}, stated: {q(r[6])}, expression: {q(r[7])}, "
            f"unit: {rg.unit(u)} }},"
        )
    body = "\n".join(items)
    doc = "\n".join(f"//! {n}" for n in notes)
    rust = (
        "//! The spec-signature table: generated by `tools/glue/gen_signatures.py` "
        f"{VERSION}. Do not edit.\n//!\n//! Sources (crate, commit, counts):\n//!\n{doc}\n//!\n"
        "//! One row per argument with a unit stated in the spec of its function, sorted by "
        "crate,\n//! function, variant, role (inputs first) and the order of the spec.\n\n"
        "use crate::dimension::Dimension;\nuse crate::rational::Rational;\n"
        "use crate::table::{Argument, Role};\nuse crate::unit::Unit;\n\n"
        f"/// The arguments with a stated unit ({len(rows)} rows).\n#[rustfmt::skip]\n"
        f"pub static ARGUMENTS: [Argument; {len(rows)}] = [\n{body}\n];\n"
    )
    (ROOT / "src" / "generated" / "signatures.rs").write_text(rust, encoding="utf-8")
    for n in notes:
        print(f"gen_signatures: {n}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
