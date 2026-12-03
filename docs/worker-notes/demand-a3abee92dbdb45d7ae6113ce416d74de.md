Implement the JavaScript WebAssembly wrapper and handwritten declarations within the four named task paths.
Read the plan and ABI first so argument and result layouts match the module.
Verify loading, named calls, errors, and declaration membership with Node, then run the project gate.
Confirmed the missing-wrapper import fails; mapped the 17-function ABI and error detail offsets before implementation.
Implemented the table-driven wrapper, exact bigint codecs, frozen records and declarations; checking JavaScript types and the wasm build next.
Built wasm successfully; initial Node calls print 0.3048 and kilo. Corrected the ambient declaration syntax and added documented executable criteria.
Strict JavaScript type checking passes. Broad Node check exposed a nonexistent test signature name; replace that test input with a table entry and rerun. Gate is running.
