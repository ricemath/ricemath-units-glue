step "Assistant: function descriptions, examples and question search"
export PYTHONDONTWRITEBYTECODE=1
export RICEMATH_UNITS_GLUE_LIB="$PWD/target/release/libricemath_units_glue_capi.so"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathunitsglue --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathunitsglue
PYTHONPATH="$PWD/python" node tests/assistant.mjs
step "Assistant: installed wheel resource and compiled backend examples"
ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" PYTHONPATH= node tests/assistant.mjs
