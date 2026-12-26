# Methods: signature

## arguments

**Definition.** Returns the rows of the generated table `ARGUMENTS` (the stated argument names and units of the other ricemath crates) for one crate, function and variant. The table is made from their spec files by `tools/glue/gen_signatures.py`.

Steps in the code: an unknown crate, function or variant gives `InvalidInput` (the name of the argument that failed); the rows of one variant are stored side by side, so the first and the last matching position give the slice.

## find_argument

**Definition.** The row of one named argument inside the slice from `arguments`; no match gives `InvalidInput` (`name`).

## check_argument

Checks that a caller unit fits the unit of an argument: it returns `conversion(unit, argument.unit)`. Same method as `conversion`; listed as a gap with it.
