Plan: move the gate job in .github/workflows/ci.yml to the shared gate image (digest from brief), full checkout, safe.directory line; strip tool installs from gate-setup.sh; update gate-prerequisites.mjs cases; apply the same to other gate jobs. Why: plain runner lacks tools, image has them.
- turn 2: only ci.yml runs gate.sh; rewriting ci.yml, gate-setup.sh, gate-prerequisites.mjs
- turn 6: ci.yml, gate-setup.sh, gate-prerequisites.mjs rewritten; running node --test
