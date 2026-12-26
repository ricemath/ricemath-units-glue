# Bibliography register

The register shows, for each public function, where its method comes from and how it works inside.
`python3 -I tools/bibliography.py --check` (in `tools/gate.sh`) checks it; `--write` makes the generated files.

Owner decision of 2026-12-25: use only public academic papers, government publications and open source
works whose licence fits MIT OR Apache-2.0. A paid standard is not read or used. A free paper gives the
formula, not the right to copy its text, tables or figures. A number from memory is not a source.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors`, `title`, `year`; when they exist `container`, `volume`,
  `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where and when the data were
  checked, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`,
  `refs` (list of `{work, locator, read, via, role}`), `note`, and `of` for `same-as`.
  `read` is `direct`, `via` (then `via` = the work that was read) or `none`. `role` is formula,
  algorithm, constants, range or see-also.
- `kind` is published, textbook, derived, definition, algorithm, constants or same-as.
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the
  equation, the steps the code does, the valid range and errors, and the derivation or the source. A
  `definition` or `derived` function has a line that starts with `**Definition.**` or `**Derivation.**`.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
  `first-gaps.txt` (this folder) holds the names at the start; it only gets shorter.

A function is complete when it is definition or derived with its definition or derivation in its section;
or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function.
A work that nobody read has `read: none` and `locator: "missing"`.

## Generated files

`--write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of the rustdoc of each
function, the Sources lines of `docs/pages/functions.md` and the README line between the marks
`bibliography:start` and `bibliography:end`. Do not edit them by hand. A new public function comes with
its entry and its method section.
