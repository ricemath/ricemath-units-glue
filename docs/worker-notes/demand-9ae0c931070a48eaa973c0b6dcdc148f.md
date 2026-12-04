Plan: rewrite tools/gate.sh (helpers, prereq block, drop skips, pin step), add .github/workflows/gate-prerequisites.mjs test. Tests run gate copy with stub bin.
Done: gate.sh rewritten, test file added. node --test and bash -n were denied by the sandbox; not run.
