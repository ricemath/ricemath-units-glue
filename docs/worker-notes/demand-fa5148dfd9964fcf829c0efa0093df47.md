Finding: dev-001 (base 78f84c8c) holds the Swift package; this branch deleted it (commit b7a32aad) and its shared files (language links, gate, check_pages, AGENTS, CHANGELOG, language-coverage) are still in the pre-Swift state.
Plan: restore the Swift files and Swift lines from the base, keep the Visual Basic work (vb/, tools/vb_gate.sh), and make the shared files hold both (Swift page swift/README.md, Visual Basic page vb/README.md).
Then run the page checks and the gate parts that can run here.
- 2026-12-26T07:27:11Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: .gitignore, AGENTS.md, CHANGELOG.md, README.md, cobol/README.md, csharp/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/language-coverage.md, docs/matlab.md, docs/pages/functions.md.
Done: Swift restored, shared files hold both languages; cargo test all green, check_pages ok; vb_gate needs the Java step output (not run alone).
