Fix run: gate fact says "1 failing test", but the shown line says "replayed 578 rows, 0 failed" (no traceback).
Plan: run tools/gate.sh, find the real failing step (tests / lint / page check), fix it in code or tests.
