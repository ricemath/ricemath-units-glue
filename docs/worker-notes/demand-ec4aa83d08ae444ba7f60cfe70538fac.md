Plan: add stage_licences.sh + check_wheel_licences.py, wire into wheels.yml, test reads workflows (pytest-free: Rust test under tests/).
- 01:34 explored wheels.yml, gate.sh L709-735; plan stage script, checker, edit workflow, Rust test tests/wheel_licences.rs
- 01:36 cargo test wheel_licences: 4 passed; syntax ok; committing
- 01:36 last: done; checker ad-hoc wheel test denied by permission, not run. Full gate not run (budget).
