# Copyright (c) 2026 Kevin J. Rice
"""Generate the fixed MATLAB bindings directly from the C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "matlab/generated"
COPY = "Copyright (c) 2026 Kevin J. Rice"
NAMES = ["product", "quotient", "power", "root", "factor_value", "conversion", "convert",
         "convert_exact", "format_base", "symbol_of", "find_unit", "find_prefix", "parse_unit",
         "convert_text", "arguments", "find_argument", "check_argument"]


def fields(text: str) -> list[tuple[str, str, str]]:
    """Decode flat C declarations, including fixed arrays."""
    return [tuple(m) for m in re.findall(r"([\w ]+?\s*\*?)\s*(\w+)(\[\d+\])?\s*;", text)]


def marshal(header: str) -> list[str]:
    """Emit typed recursive readers and writers; integers retain all their bits."""
    lines: list[str] = []
    leaves = {"int32_t": "mxINT32_CLASS", "uint64_t": "mxUINT64_CLASS",
              "int64_t": "mxINT64_CLASS", "double": "mxDOUBLE_CLASS", "float": "mxSINGLE_CLASS"}
    for typ, cls in leaves.items():
        lines += [f"static inline {typ} r_{typ}(Context *ctx, const mxArray *a, mwIndex i) {{",
                  f"(void)ctx; {typ} v; leaf(a, i, &v, {cls}); return v; }}",
                  f"static inline mxArray *w_{typ}({typ} v) {{",
                  f"mxArray *a = mxCreateNumericMatrix(1, 1, {cls}, mxREAL);",
                  "memcpy(mxGetData(a), &v, sizeof(v)); return a; }"]
    for typ, body in re.findall(r"typedef struct (\w+) \{ (.*?) \} \w+;", header):
        if typ in {"RmUnitsglueErrorDetail", "RmUnitsglueSummary", "RmUnitsglueLimit",
                   "RmUnitsglueStats", "RmUnitsglueTableSummary"}:
            continue  # the statistics structures are for C callers; MATLAB does not bind them
        if typ == "RmUnitsglueText":
            lines += [f"static inline {typ} r_{typ}(Context *ctx, const mxArray *a, mwIndex i) {{",
                      "(void)i; char *s = read_text(ctx, a);",
                      f"{typ} v = {{(const uint8_t *)s, strlen(s)}}; return v; }}",
                      f"static inline mxArray *w_{typ}({typ} v) {{ return string(v.ptr, v.len); }}"]
            continue
        members = [(t.strip(), n, arr) for t, n, arr in fields(body)]
        lines += [f"static inline {typ} r_{typ}(Context *ctx, const mxArray *a, mwIndex i) {{",
                  f"{typ} v;"]
        for t, name, arr in members:
            if arr:
                lines += [f'const mxArray *d = field(a, i, "{name}");',
                          'require(mxGetNumberOfElements(d) == 7, "Expected seven exponents");',
                          "for (mwIndex j = 0; j < 7; ++j) {",
                          f" v.{name}[j] = r_{t}(ctx, d, j); }}"]
            else:
                lines += [f'v.{name} = r_{t}(ctx, field(a, i, "{name}"), 0);']
        lines += ["return v; }", f"static inline mxArray *w_{typ}({typ} v) {{",
                  "const char *names[] = {" + ", ".join(f'"{n}"' for _, n, _ in members) + "};",
                  f"mxArray *a = mxCreateStructMatrix(1, 1, {len(members)}, names);"]
        for t, name, arr in members:
            value = f"w_{t}(v.{name})"
            if arr:
                lines += ["mxArray *d = mxCreateNumericMatrix(1, 7, mxINT32_CLASS, mxREAL);",
                          f"memcpy(mxGetData(d), v.{name}, sizeof(v.{name}));"]
                value = "d"
            lines += [f'mxSetField(a, 0, "{name}", {value});']
        lines += ["return a; }"]
    return lines


def signature(header: str, name: str) -> str:
    """Require every scoped export and its precision twin to remain present."""
    match = re.search(rf"int32_t rm_unitsglue_{name}\((.*?)\);", header)
    if match is None:
        msg = f"Missing scoped C export: {name}"
        raise ValueError(msg)
    return match.group(1)


def buffer_call(header: str, name: str, suffix: str) -> list[str]:
    """Bind the fixed dimension input and caller-owned byte or argument buffer."""
    signature(header, name + suffix)
    lines = [f"static mxArray *call_{name}{suffix}",
             "(Context *ctx, const mxArray **inputs, const mwIndex *ix) { (void)ix;"]
    if name == "format_base":
        return [*lines,
            "require(mxGetNumberOfDimensions(inputs[0]) == 2 &&",
            " (mxGetM(inputs[0]) == 1 || mxGetN(inputs[0]) == 1) &&",
            ' mxGetNumberOfElements(inputs[0]) == 7, "Expected seven exponents in a vector");',
            "int32_t d[7];",
            "for (mwIndex j = 0; j < 7; ++j) { d[j] = r_int32_t(ctx, inputs[0], j); }",
            "/* Seven symbols (at most 3 bytes), ^, 11 signed digits, six separators. */",
            "uint8_t buf[7 * (3 + 1 + 11) + 6]; size_t written;",
            "size_t cap = read_capacity(inputs[1]); if (cap > sizeof(buf)) { cap = sizeof(buf); }",
            "RmUnitsglueErrorDetail detail;",
            f"int32_t code = rm_unitsglue_{name}{suffix}",
            "((const int32_t (*)[7])&d, buf, cap, &written, &detail);",
            "if (finish(ctx, code, &detail)) {",
                      " return mxCreateDoubleMatrix(0, 0, mxREAL); }",
            "mxArray *result = mxCreateNumericMatrix((mwSize)written, 1, mxUINT8_CLASS, mxREAL);",
            "memcpy(mxGetData(result), buf, written); return result; }"]
    typ = "RmUnitsglueArgument" + suffix
    body = re.search(rf"typedef struct {typ} \{{ (.*?) \}}", header)
    if body is None:
        msg = f"Missing C buffer type: {typ}"
        raise ValueError(msg)
    members = [(t.strip(), n) for t, n, _ in fields(body.group(1))]
    lines += [f"char *{arg} = read_text(ctx, inputs[{index}]);"
              for index, arg in enumerate(("krate", "function", "variant"))]
    lines += ["size_t cap = read_capacity(inputs[3]);",
              f"{typ} *buf = mxCalloc(cap == 0 ? 1 : cap, sizeof(*buf));",
              "size_t written; RmUnitsglueErrorDetail detail;",
              f"int32_t code = rm_unitsglue_{name}{suffix}",
              "((const uint8_t *)krate, strlen(krate), (const uint8_t *)function,",
              " strlen(function), (const uint8_t *)variant, strlen(variant),",
              " buf, cap, &written, &detail);",
              "if (code != 0) { mxFree(buf); finish(ctx, code, &detail);",
              " return mxCreateDoubleMatrix(0, 0, mxREAL); }",
              "const char *names[] = {" + ", ".join(f'"{n}"' for _, n in members) + "};",
              f"mxArray *result = mxCreateStructMatrix((mwSize)written, 1, {len(members)}, names);",
              "for (mwIndex j = 0; (size_t)j < written; ++j) {"]
    lines += [f'mxSetField(result, j, "{n}", w_{t}(buf[j].{n}));' for t, n in members]
    return [*lines, "} mxFree(buf); finish(ctx, code, &detail); return result; }"]


def generate() -> tuple[dict[str, str], list[str]]:
    """Build all outputs in memory from the approved operation names and header types."""
    header = (ROOT / "capi/include/ricemath_unitsglue.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    lines = ["/* Generated by tools/matlab/gen_mex.py. Do not edit. */", *marshal(header)]
    entries, skipped = [], []
    for name in NAMES:
        params = signature(header, name)
        buffered = name in {"format_base", "arguments"}
        if ("buf" in params or "(*" in params) and not buffered:
            skipped.append(name)
            continue
        names = [n for _, n, _ in fields(params.replace(", ", "; ") + ";")[:-2]
                 if not n.endswith("_len")]
        if buffered:
            names = (["d", "buf_cap"] if name == "format_base" else
                     ["krate", "function_name", "variant", "buf_cap"])
        for suffix in ("", "_f32"):
            if buffered:
                lines += buffer_call(header, name, suffix)
                continue
            declarations = fields(signature(header, name + suffix).replace(", ", "; ") + ";")
            lines += [f"static mxArray *call_{name}{suffix}",
                      "(Context *ctx, const mxArray **inputs, const mwIndex *ix) { (void)ix;"]
            call, index = [], 0
            for raw, arg, _ in declarations[:-2]:
                typ = raw.strip()
                if arg.endswith("_len"):
                    call.append(f"strlen({arg[:-4]})")
                    continue
                base = typ.replace("const ", "").replace("*", "").strip()
                if base == "uint8_t":
                    lines += [f"char *{arg} = read_text(ctx, inputs[{index}]);"]
                    call.append(f"(const uint8_t *){arg}")
                else:
                    lines += [f"{base} {arg} = r_{base}(ctx, inputs[{index}], ix[{index}]);"]
                    call.append(("&" if "*" in typ else "") + arg)
                index += 1
            out = declarations[-2][0].replace("*", "").strip()
            lines += [f"{out} result; RmUnitsglueErrorDetail detail;",
                      f"int32_t code = rm_unitsglue_{name}{suffix}",
                      f"({', '.join(call)}, &result, &detail);",
                      "if (finish(ctx, code, &detail)) {",
                      " return mxCreateDoubleMatrix(0, 0, mxREAL); }",
                      f"return w_{out}(result); }}"]
        entries.append(f'{{"{name}", {len(names)}, {int(buffered)}, call_{name}, call_{name}_f32}}')
        names = ["function_name" if n == "function" else n for n in names]
        usage = ", ".join(names)
        help_text = (
            "% Inputs: d is a real seven-element int32 vector; optional buf_cap defaults to 111.\n"
            "% Outputs: uint8 column of base-form bytes, without a trailing zero.\n"
            if name == "format_base" else
            "% Inputs: krate/function_name/variant are text; buf_cap is caller row capacity.\n"
            "% Outputs: column of argument structs; buf_cap must hold the complete result.\n"
            if name == "arguments" else
            "% Inputs: unit structs (SI dimensions), real values in from/to units, or UTF-8 text.\n"
            "% Outputs: real arrays or C field structs; integer limbs retain their exact class.\n")
        files[f"+ricemath/+unitsglue/{name}.m"] = (
            f"function [result, err] = {name}({usage})\n"
            f"% {name.upper()} Call the C {name} operation.\n"
            f"% result = ricemath.unitsglue.{name}({usage})\n"
            f"{help_text}"
            "% [result, err] returns C status details without throwing; err is empty on success.\n"
            "% Errors: ricemath:unitsglue:<C kind name>, with Rust Display text.\n"
            f"% {COPY}\n\n"
            + ("    if nargin < 2; buf_cap = 111; end\n" if name == "format_base" else "")
            + f"    [result, err] = ricemath_unitsglue_call('{name}', {usage});\n"
            "    if nargout < 2 && ~isempty(err)\n"
            "        error(['ricemath:unitsglue:', err.kind_name], '%s', err.message);\n"
            "    end\nend\n")
    lines += ["static const Entry entries[] = {" + ",\n".join(entries) + "};"]
    files["ricemath_unitsglue_mex_table.h"] = "\n".join(lines) + "\n"
    files["+ricemath/+unitsglue/version.m"] = (
        "function [result, err] = version()\n% VERSION Return the C library version.\n"
        "% result = ricemath.unitsglue.version(); no inputs, output is version text.\n"
        f"% {COPY}\n\n    [result, err] = ricemath_unitsglue_call('version');\nend\n")
    return files, skipped


def main() -> int:
    """Write outputs or compare every generated path, including stale files."""
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("check", "list", "list-skipped"):
        parser.add_argument("--" + option, action="store_true")
    options = parser.parse_args()
    files, skipped = generate()
    if options.list or options.list_skipped:
        bound = [n for n in NAMES if n not in skipped]
        selected = skipped if options.list_skipped else bound
        if selected:
            print("\n".join(selected))
        return 0
    paths = {str(p.relative_to(OUT)) for p in OUT.rglob("*") if p.is_file()}
    changed = False
    for name in sorted(paths | files.keys()):
        path = OUT / name
        actual = path.read_text() if path.exists() else ""
        expected = files.get(name, "")
        if options.check:
            if name not in files or not path.exists() or actual != expected:
                changed = True
                diff = difflib.unified_diff(actual.splitlines(keepends=True),
                                            expected.splitlines(keepends=True),
                                            fromfile=name, tofile=name + " (generated)")
                print("".join(diff) or f"--- {name}\n+++ {name} (stale file)")
        elif name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
        else:
            path.unlink()
    return int(changed)


if __name__ == "__main__":
    raise SystemExit(main())
