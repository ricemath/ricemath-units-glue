Finding: dev-001 (base 78f84c8c) holds the Swift package; this branch deleted it (commit b7a32aad) and its shared files (language links, gate, check_pages, AGENTS, CHANGELOG, language-coverage) are still in the pre-Swift state.
Plan: restore the Swift files and Swift lines from the base, keep the Visual Basic work (vb/, tools/vb_gate.sh), and make the shared files hold both (Swift page swift/README.md, Visual Basic page vb/README.md).
Then run the page checks and the gate parts that can run here.
