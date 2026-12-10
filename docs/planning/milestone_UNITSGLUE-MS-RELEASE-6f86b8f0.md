# Milestone UNITSGLUE-MS-RELEASE-6f86b8f0: Release: the next version

- UNITSGLUE-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | aef6222904d99707482c9859276460cdda87be12
- UNITSGLUE-PYTHON-PYO3-PYRMUNITSGLUE | Python pyrmunitsglue by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - UNITSGLUE-PYTHON-PYO3-PYRMUNITSGLUE-1 | pyo3 package python/pyo3 with module pyrmunitsglue._native_pyo3 and the exception classes of _errors.py | 07ac72d9531240cf2176da84470508d212d91873
    - UNITSGLUE-PYTHON-WHEEL-PYRMUNITSGLUE | Python wheel pyrmunitsglue: the Rust C library inside a platform wheel, import package pyrmunitsglue, gate step, wheel workflow | 05f9ae00a7efd1fb89dda6cb5ce1d97b02505f34
  - UNITSGLUE-PYTHON-PYO3-PYRMUNITSGLUE-2 | pyo3 functions with the same names, parameters, defaults and f64/f32 forms as the ctypes package, by source module | ed41cf6901781d65491027194f64e8b51fe10da9
  - UNITSGLUE-PYTHON-PYO3-PYRMUNITSGLUE-3 | pyo3 replay, __init__ switch, maturin wheel with gate wheel step, wheels workflow and docs/python.md | b6d4294a3950448d8efc2ae4cc5c40970be6c76a
- UNITSGLUE-SVERIF-4-RECHECK-3 | Unitsglue SVERIF recheck 3: check the open findings again after the fix rows, write the new grade and the next follow-ups | b771cdf4f6c68cfe9d5ba3431cc75d38ffd9ae3b
  - UNITSGLUE-SVERIF-FIX-R3-1-CORE-BOUNDARY-PROOFS | Unitsglue SVERIF: Prove the core algebra boundaries still open | 069353636c74689aed8c408a48e3c8371c2648b5
  - UNITSGLUE-SVERIF-FIX-R3-2-BINDING-FRESH-CHECKS | Unitsglue SVERIF: Add fresh per-export checks for the C, Go and exact-record bindings | 8d048d5df40537c93fba54ab6d878ba944b16c78
  - UNITSGLUE-SVERIF-FIX-R3-3-DOCS-AND-D7 | Unitsglue SVERIF: Close the documentation and tolerance statements | 8370d8be117f2d50ce8334335f56d95cd39e737c
