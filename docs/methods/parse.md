# Methods: parse

## parse_unit

Reads a unit from text.

**Definition.** Grammar: `expr = term { ("*" | "/") term }` (left to right); `term = atom [ "^" integer ]`; `atom = "1" | "(" expr ")" | symbol`; spaces are skipped; `symbol` is letters, `_` and the micro sign.

Steps in the code: first, when the trimmed text is exactly the symbol of an affine unit (degC, degF), return it. Otherwise a recursive descent parser: each symbol goes to `find_unit`, and an affine unit inside a compound gives `AffineInCompound`; `^` takes an integer of at most 99 in absolute value and calls `power`; `*` calls `product`, `/` calls `quotient`; at most 8 open parentheses; a byte left after the expression gives `Syntax` with its position.

## convert_text

Parses `from` and `to` with `parse_unit`, then calls `convert`. The value must be finite. Same method as `convert`; listed as a gap with it.
