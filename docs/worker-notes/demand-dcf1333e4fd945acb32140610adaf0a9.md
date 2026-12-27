# Worker notes: UNITSGLUE-PACKAGES-CARRY-LICENCE-TEXTS
- Plan: add tools/third_party_notices.py from the packet text, run --write to build NOTICE last section.
- Fix libm licence line in NOTICE to MIT; copy NOTICE into go/, fortran/ and python/ wheel copies.
- Add gate step --check; add a test comparing copies; keep gate green only via focused tests (no full gate).
- 1st min: wrote tools/third_party_notices.py; next run --write, fix libm line
- 6th min: NOTICE written + libm fixed; go/NOTICE copied; next gate step + python wheel copy
- 9th min: gate step added, pyproject license-files + gitignore done; wheels.yml copy step still to do
- 12th min: reverted pyproject license-files (no copy step yet, would break build). Remaining: wheels.yml copy step, CHANGELOG. Committing.
