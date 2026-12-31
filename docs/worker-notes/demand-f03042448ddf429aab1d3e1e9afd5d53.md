I will inspect the current user-facing registry wording and relevant page checks.
I will update the install instructions and add or adjust a focused check under the allowed paths.
I will run only the page check and directly affected tests, since the task forbids running the whole gate here.
I found existing page-level checker `tools/check_pages.py` and its self-test; it scans user facing Markdown but only bans two registry phrases today.
I’m replacing stale install claims and extending that checker with registry-absence patterns plus an explicit failing-page mutation case.
The page checker self-test and full focused page check both pass; the test mutation specifically reports the stale NuGet sentence.
I confirmed `<Authors>Kevin J. Rice</Authors>` already exists in the C# project file; I did not change it.
The full tools/gate.sh was not run because the session instruction prohibits it; final review can run the complete gate.
