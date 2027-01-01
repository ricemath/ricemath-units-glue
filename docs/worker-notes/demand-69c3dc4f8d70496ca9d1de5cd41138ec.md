I will continue the existing C number forms implementation and resolve the retained Visual Basic page coverage failure.
I will read the repository plan and local rules, then check the implementation and focused coverage tests.
I will preserve existing signatures and fixtures and run affected tests and lint checks without the whole gate.
The retained failure comes from vb/tests/Program.vb PageNames: the page does not name the four new integer and ratio C exports. Existing C number-form tests are running; I will reproduce the VB check and add the four page omission reasons.
Added the four missing C integer/ratio omission reasons to vb/README.md. The shared page checker and number-form generator checks pass. mw-test initially tried pytest collection for Rust; reran with --full to use focused cargo tests. Native build and VB tests are in progress.
Workspace cargo fmt and Clippy pass, and lint standard v1 passes both checks. PHP declarations and the C-header generators are being checked. I am testing the existing VB PageNames check against both the original page and the corrected page to prove the failure and fix.
