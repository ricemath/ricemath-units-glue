I will inspect the repository plan and current Perl parse/signature implementation.
I will add or correct the five requested functions and their fixture replay tests.
I will verify error classes and edge inputs, then run the project gate.
I will keep changes within the authorized task paths and record validation results here.
The inherited five-function implementation passes its focused test (412 assertions); all C exports already exist. I will strengthen replay counts and edge coverage, and check lint and the full gate.
Added explicit counts for all 323 fixture rows and edge tests. The new f32 overflow test failed because parsing preceded typed-value validation; corrected convert_text to round before validation. The Unicode test now explicitly uses Perl's UTF-8 flag.
The focused suite passes 451 assertions, including 323 fixture replays. Corrected inherited Perl lint findings in the task files (ambiguous variable, regex complexity, argument unpacking, test terminator) and applied perltidy. Full gate and complete Perl suite are running.
