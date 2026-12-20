The publish job lacks checkout before its version check.
I will add the specified pinned checkout as its first step.
I will verify step order and uniqueness, then run the repository gate.
Only the workflow implementation will change; this required session record is auxiliary.
The Node assertions failed before the edit and passed afterward; the workflow differs only by the checkout insertion. Action-pin validation passes, the optional wheels checker is absent, and the full gate is running.
