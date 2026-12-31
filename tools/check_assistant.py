"""Check docs/assistant/: coverage, true examples, and word search.

Usage: PYTHONPATH=python check_assistant.py PACKAGE [--write | --self-test]
PACKAGE is the Python package. --write puts the example results and copy into it.
"""

import copy
import dataclasses
import importlib
import inspect
import json
import math
import re
import sys
import typing
from array import array
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
DATA, QUESTIONS = "docs/assistant/functions.json", "docs/assistant/questions.tsv"
FORMS = ("_u", "_propagate", "_f32", "_batch", "_exact")
FIELDS = {
    "function": str,
    "summary": str,
    "other_names": list,
    "group": str,
    "whole_task": bool,
    "inputs": list,
    "outputs": list,
    "forms": list,
    "example": dict,
    "source": str,
}
WEIGHTS = (("function", 3.0), ("other_names", 3.0), ("summary", 1.0), ("group", 1.0))
COMMON = frozenset(
    re.findall(
        r"\w+",
        "a an and are at be by can do does for from get give has have how i if in is it me my of"
        " on or per that the this to what when which will with",
    )
)
SUMMARY, FIRST, WORD_START, PHRASE = 100, 3, 4, 20.0
OTHER_NAMES, QUESTION_COUNT = range(2, 9), range(20, 51)
Entry = dict[str, typing.Any]
Function = Callable[..., object]


def words(value: object) -> list[str]:
    """Return the words of text or a list of texts in lower case."""
    text = " ".join(map(str, value)) if isinstance(value, list) else str(value)
    return re.findall(r"[a-z0-9]+", text.lower())


def public(package: ModuleType) -> dict[str, Function]:
    """Return exported plain functions, including the compiled wheel functions."""
    every = {
        n: f for n, f in vars(package).items()
        if n in package.__all__ and (inspect.isfunction(f) or inspect.isbuiltin(f))
    }
    bases = {n: next((n.removesuffix(e) for e in FORMS if n.endswith(e)), "") for n in every}
    return {n: f for n, f in every.items() if bases[n] not in every}


def build(kind: object, value: object) -> object:
    """Make package records and buffers from their JSON fields."""
    package = importlib.import_module("pyrmathunitsglue")
    if isinstance(value, dict):
        # ctypes operations have no annotations; the documented fields identify records.
        if {"exponents", "factor_num"} <= value.keys():
            return package.Unit(**{**value, "exponents": tuple(value["exponents"])})
        if {"num", "den"} == value.keys():
            return package.Rational(**value)
        if {"role", "unit", "krate"} <= value.keys():
            return package.Argument(**{**value, "unit": build(None, value["unit"])})
        if {"nominal", "std_dev"} == value.keys():
            return package.Measured(**value)
        if set(value) == {"buffer", "values"}:
            return array(value["buffer"], value["values"])
        if set(value) == {"bytearray"}:
            return bytearray(value["bytearray"])
        if isinstance(kind, type):
            return kind(**value)
    if isinstance(value, list):
        args = typing.get_args(kind)
        return [build(args[0] if args else None, x) for x in value]
    return value


def simple(value: object) -> object:
    """Return JSON data, preserving each field of result records and arrays."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return {f.name: simple(getattr(value, f.name)) for f in dataclasses.fields(value)}
    if hasattr(value, "_asdict"):
        return {k: simple(v) for k, v in value._asdict().items()}
    if hasattr(value, "tolist"):
        return simple(value.tolist())
    if isinstance(value, list | tuple | array):
        return [simple(x) for x in value]
    return value if isinstance(value, bool | int | float | str | None) else str(value)


def same(a: object, b: object) -> bool:
    """Compare results, allowing the last digits to differ on another computer."""
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(map(same, a, b))
    if isinstance(a, float) and isinstance(b, int | float):
        return a == b or math.isclose(a, b, rel_tol=1e-12)
    return a == b


def run(function: Function, entry: Entry) -> object:
    """Call the example, including the output buffers of the batch operation."""
    kinds = typing.get_type_hints(function) if not inspect.isbuiltin(function) else {}
    arguments = entry["example"]["arguments"]
    built = {k: build(kinds.get(k), v) for k, v in arguments.items()}
    result = simple(function(**built))
    if entry["function"] == "call_batch":
        return {"return": result, "outputs": simple(built["outputs"]), "status": simple(built["status"])}
    return result


def search(entries: list[Entry], question: str) -> list[str]:
    """Return functions in the word search order of the MCP server."""
    asked = [w for w in words(question) if w not in COMMON]
    texts = [{f: words(e[f]) for f, _ in WEIGHTS} for e in entries]

    def hit(word: str, there: list[str]) -> bool:
        return any(w == word or (len(word) >= WORD_START and w.startswith(word)) for w in there)

    often = {w: sum(hit(w, t["function"] + t["summary"]) for t in texts) for w in asked}
    order = []
    for entry, text in zip(entries, texts, strict=True):
        score = 0.0
        for word in asked:
            best = max((weight for f, weight in WEIGHTS if hit(word, text[f])), default=0.0)
            score += best * (1 + math.log(1 + len(entries) / (1 + often[word])))
        phrase = " ".join(text["summary"] + text["other_names"])
        if score and len(asked) > 1 and f" {
