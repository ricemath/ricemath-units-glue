# Open follow-ups

## F1e — D6.6, grade B: obsolete PLAN wording

PLAN still defers present bindings and says no code exists and no CI workflow exists.
The report's proposed-corrections table names the sentences; present D5 checks remain required.
The owner standing rule prohibits changing an accepted task plan, so this task cannot edit it.
An owner decision must establish an authorized way to classify or correct historical plan text.

Given the retained PLAN and current implementation, when an authorized disposition is
reviewed, then `tests/sverif.rs::final_recheck_grade_matches_open_findings` and
`tests/sverif.rs::recheck_report_and_followup_contract` must agree with the resulting grade;
D6.6 cannot be silently waived or a plan edited contrary to the standing rule.

## L1 — D1.13, grade B: missing pinned upstream inventory

The three original pinned upstream public-name inventories and signature input specs
listed in the report are absent. Generated local names cannot prove upstream completeness.
These are permitted sources, but this offline recheck cannot retrieve them. This is a
source-availability limit, not a request to use a paid standard or another units library.

Given the exact pinned permitted inputs, when an independent inventory comparison is
performed, then every public name must be classified as scoped, explicitly excluded or
uncovered; record that evidence in docs/sverif/report.md and check the report contract.

## L2 — D6.3, grade B: historical direct-read claim

The signature generator's direct-read claim needs the original pinned signature specs
for independent confirmation. Retained extraction headers are insufficient. Preserve truthful
source, locator and read states until the actual permitted inputs can be inspected.

Given those pinned inputs, when the extraction/citation comparison is performed, then
record verified locators and any discrepancy in docs/sverif/report.md and rerun
`tests/sverif.rs::recheck_report_and_followup_contract`.

## D7.7 — factory gate validation pending

This session is forbidden to execute the full gate. Historical GATE GREEN runs do not
prove this head. No gate step or prerequisite was weakened.

Given the completed recheck head, when the factory runs `tools/gate.sh`, then it must
exit 0 with final line `GATE GREEN`; record the head and result before closing D7.7.
