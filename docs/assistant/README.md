# Assistant catalog

`functions.json` describes the exported Python operations. Precision and exact-arithmetic
variants appear in `forms` on their base function, including `convert_exact_f32`.
`questions.tsv` exercises the same weighted word search used by the checker.

The input order follows the Python signature, including optional bulk statistics keywords.
Unit `1` denotes a pure number or metadata rather than a measured quantity. A unit record
describes dimensions and scale; it is metadata, not a measurement. Units such as `from_`,
`to`, `from_units[i]`, and `to_unit` refer to the unit selected by that input. Bulk column
units depend on the selected operation, as described in the [bulk guide](../guide/bulk-data.md).

Examples store records as objects of their fields. The checker builds `Unit`, `Argument`,
`Rational`, and `Measured` objects as needed. `{"bytearray": 64}` requests a writable buffer
of 64 bytes; `{"buffer": "d", "values": [...]}` requests a float64 buffer, and buffer code
`i` requests the row-status integer buffer. Batch results include the return value and the
mutated output and status buffers. Result records retain their fields in JSON.

Sources refer to keys in the [bibliography](../bibliography/README.md), or to the documented
definition or derivation. A bibliography key does not claim that a source previously marked
unread has now been read. Bulk wrappers introduce no new formula. Their operations use the
methods of the scalar functions.

After changing an example, regenerate both catalog copies and inspect its result:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathunitsglue --write
```

Check catalog coverage, example results, and search without rewriting files:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathunitsglue --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathunitsglue
mw-test tests/assistant.mjs
```

The Node regression script also opens `assistant.json` with `importlib.resources.files`.
Set `ASSISTANT_PYTHON` to the Python executable of a virtual environment containing the built
wheel to test the installed resource and compiled backend. The assistant gate step tests both
the source package and the installed wheel.
