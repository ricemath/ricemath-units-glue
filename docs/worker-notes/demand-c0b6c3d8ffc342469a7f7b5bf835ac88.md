Plan: add docs/pages/examples.md (3+ worked examples, Rust+Python, checked by existing doc example tooling), README link after ## Install, CHANGELOG.d entry. Run focused tests only.
- page + tests/worked_examples.rs written; next: run focused test, README line, CHANGELOG.d
- focused tests: worked_examples 4 pass; doc_examples link test fails on README bibliography link (check if base also fails)
- last: fmt+clippy clean, committing; remaining: doc_examples link failure pre-existing (README links docs/pages/bibliography.md absent in base)
