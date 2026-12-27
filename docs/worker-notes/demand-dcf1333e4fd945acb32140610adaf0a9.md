# Worker notes: UNITSGLUE-PACKAGES-CARRY-LICENCE-TEXTS
- Plan: add tools/third_party_notices.py from the packet text, run --write to build NOTICE last section.
- Fix libm licence line in NOTICE to MIT; copy NOTICE into go/, fortran/ and python/ wheel copies.
- Add gate step --check; add a test comparing copies; keep gate green only via focused tests (no full gate).
- 1st min: wrote tools/third_party_notices.py; next run --write, fix libm line
- 6th min: NOTICE written + libm fixed; go/NOTICE copied; next gate step + python wheel copy
