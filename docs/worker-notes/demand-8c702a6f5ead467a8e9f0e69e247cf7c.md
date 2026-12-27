Plan: move the gate job in .github/workflows/ci.yml to the shared gate image (digest from brief), full checkout, safe.directory line; strip tool installs from gate-setup.sh; update gate-prerequisites.mjs cases; apply the same to other gate jobs. Why: plain runner lacks tools, image has them.
- turn 2: only ci.yml runs gate.sh; rewriting ci.yml, gate-setup.sh, gate-prerequisites.mjs
- turn 6: ci.yml, gate-setup.sh, gate-prerequisites.mjs rewritten; running node --test
- 2026-12-27T19:45:36Z launcher: no commit for 60 s; 124 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8c702a6f5ead467a8e9f0e69e247cf7c.md.
- 2026-12-27T19:46:37Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8c702a6f5ead467a8e9f0e69e247cf7c.md.
