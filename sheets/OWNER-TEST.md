# Google Sheets pilot: test in 15 minutes

Goal: find out if Apps Script can start the WebAssembly module, and how fast. One function, RM_CONVERT. Nothing is published.

1. Get the released module: `npm pack @ricemath/units-glue@0.1.2`, then unpack the tarball. The file is `package/units-glue.wasm`.
2. Build the script file: `node sheets/build.mjs package/units-glue.wasm units-glue-sheets.js`.
3. Make a new spreadsheet. Open Extensions, Apps Script. Delete the sample code, paste the whole file, save.
4. In a cell type `=RM_UNITS_TEST()`. Allow the script if asked. Write the seven lines in the table below.
5. In a cell type `=RM_CONVERT(30, "psi", "Pa")`. The answer must be 206842.718795051.
6. Fill 1,000 cells with one function each (for example `=RM_CONVERT(A1, "psi", "Pa")` for a column of numbers). Write the time to the last answer.
7. Put 1,000 numbers in A1:A1000. In one cell type `=RM_CONVERT(A1:A1000, "psi", "Pa")`. Write the time.
8. Try a wrong input: `=RM_CONVERT(1, "psi", "Pq")`, an empty cell, a text in place of a number, and a bad cell inside a range. Each must show a plain sentence with the argument name. None may show 0 or an empty cell.
9. Try the delay: `=RM_UNITS_TEST_DELAY(1)`, then 5, 10, 30 and 60. Write which ones answer and which fail.
10. In the Apps Script project, write the total size of the project and if it saves.

| Item | Answer |
| --- | --- |
| typeof WebAssembly | |
| typeof WebAssembly.Module | |
| typeof TextEncoder | |
| First call, milliseconds (engine start) | |
| 1,000 values, milliseconds | |
| Cases that differ in any bit (of 200) | |
| File size, bytes | |
| RM_CONVERT(30, "psi", "Pa") | |
| 1,000 cells, one function each, time | |
| 1,000 cells, one call on a range, time | |
| Wrong inputs: plain sentences? | |
| Delay 1 / 5 / 10 / 30 / 60 | |
| Total size of the project | |
| Does it save? | |

Decision rule: go on when 1,000 cells in one call take less than 10 seconds and no case differs in a bit.
When the engine does not load, the next try is a form in plain JavaScript without wasm.
