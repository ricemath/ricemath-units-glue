// Copyright (c) 2026 Kevin J. Rice
// Given an installed package, check its resource, examples, and search regressions.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const script = String.raw`
import copy
import importlib.resources
import json
import os
import pathlib
import runpy
import sys
import pyrmathunitsglue as package

root = pathlib.Path(sys.argv[1])
if os.environ.get("ASSISTANT_PYTHON"):
    assert pathlib.Path(sys.prefix).resolve() in pathlib.Path(package.__file__).resolve().parents
    assert package.Unit is sys.modules["pyrmathunitsglue._native_pyo3"].Unit
checker = runpy.run_path(str(root / "tools/check_assistant.py"))
data = json.loads((root / checker["DATA"]).read_text())
questions = [line.split("\t") for line in (root / checker["QUESTIONS"]).read_text().splitlines()]
functions = checker["public"](package)
assert not checker["check"](data, questions, functions)
assert not checker["self_test"](data, questions, functions)
for entry in data["functions"]:
    name = entry["function"]
    missing = copy.deepcopy(data)
    missing["functions"] = [e for e in missing["functions"] if e["function"] != name]
    assert f"{name}: no entry" in checker["check"](missing, questions, functions)
    wrong = copy.deepcopy(entry)
    wrong["example"]["result"] = "incorrect"
    assert any("the example" in e for e in checker["check_entry"](wrong, functions, {entry["group"]}))
    expected_forms = []
    for candidate in package.__all__:
        bare = candidate
        while any(bare.endswith(suffix) for suffix in checker["FORMS"]):
            bare = next(bare.removesuffix(suffix) for suffix in checker["FORMS"]
                        if bare.endswith(suffix))
        if bare == name and candidate != name:
            expected_forms.append(candidate)
    assert entry["forms"] == sorted(expected_forms)
    result = entry["example"]["result"]
    if name in {"product", "quotient", "power", "root", "find_unit", "parse_unit"}:
        assert isinstance(result, dict) and "exponents" in result
assert {e["group"] for e in data["functions"] if any(n == e["function"] for _, n in questions)} == {
    g["id"] for g in data["groups"]}
assert checker["search"](data["functions"], "zzz") == []
examples = {e["function"]: e["example"]["result"] for e in data["functions"]}
assert examples["convert_text"] == 0.0
assert examples["bulk_shape"] == [0, 3, 1]
assert len(examples["arguments"]) == 10
assert examples["arguments"][0]["name"] == "t_dry_bulb"
assert examples["find_argument"]["name"] == "pressure"
assert examples["find_argument"]["stated"] == "Pa"
assert examples["check_argument"] == {
    "ratio": {"num": 1, "den": 1}, "pi": 0, "zero": {"num": 0, "den": 1}}
assert examples["conversion"] == {
    "ratio": {"num": 381, "den": 1250}, "pi": 0, "zero": {"num": 0, "den": 1}}
assert examples["find_unit"]["factor_num"] == 381
assert examples["find_unit"]["factor_den"] == 1250
assert examples["parse_unit"]["exponents"] == [1, 1, -2, 0, 0, 0, 0]
assert examples["product"]["exponents"] == [1, 2, -2, 0, 0, 0, 0]
assert examples["quotient"]["exponents"] == [0, 1, -1, 0, 0, 0, 0]
assert examples["power"]["exponents"] == [0, 2, 0, 0, 0, 0, 0]
assert examples["root"]["exponents"] == [0, 1, 0, 0, 0, 0, 0]
assert examples["format_base"] == "kg*m*s^-2"
assert examples["symbol_of"] == "N"
assert examples["find_prefix"]["exponent"] == 3
assert abs(examples["convert"] - 0.9144) < 1e-12
assert abs(examples["factor_value"] - 0.3048) < 1e-12
assert examples["call_batch"]["status"] == [0, 0]
assert examples["call_batch"]["outputs"][0] == [2.0, 4.0]
assert examples["call_array"] == [[[2.0, 4.0]], [0, 0]]
assert examples["convert_table"]["converted"] == 2
assert examples["convert_table"]["failed"] == 0
assert abs(examples["convert_table"]["values"][0] - 0.3048) < 1e-12
assert abs(examples["convert_table"]["values"][1] - 0.9144) < 1e-12
resource = importlib.resources.files("pyrmathunitsglue").joinpath("assistant.json")
assert resource.read_bytes() == (root / checker["DATA"]).read_bytes()
print(f"assistant resource and regressions: good, {len(functions)} functions")
`;
const done = spawnSync(process.env.ASSISTANT_PYTHON || 'python3', ['-c', script, root], {
  cwd: '/tmp',
  env: {
    ...process.env,
    PYTHONDONTWRITEBYTECODE: '1',
    PYTHONPATH: process.env.ASSISTANT_PYTHON ? '' : `${root}python`,
  },
  encoding: 'utf8',
  timeout: 55000,
});
assert.equal(done.error, undefined);
assert.equal(done.status, 0, done.stderr || done.stdout);
process.stdout.write(done.stdout);
