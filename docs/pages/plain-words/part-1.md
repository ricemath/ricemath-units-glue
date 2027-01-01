# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### status_code

**In plain words:** Gives you one small whole number for each kind of failure that the library can report. Use it when a spreadsheet column or a program in another language needs a short code for a failed row.

### call_batch

**In plain words:** Runs one of the listed functions on a whole column of rows in one call and fills the results and a status for each row. Use it to convert a long list of measurements from a file at once.

### call_batch_f32

**In plain words:** Does the same job as the whole-column call, but with smaller numbers that take half the memory. Use it for a very long list, such as a big sensor log, when less precision is enough.
