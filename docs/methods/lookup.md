# Methods: lookup

## find_unit

Finds a unit by symbol, with an optional SI prefix.

Steps in the code: first an exact match in `UNITS`. Otherwise try the prefix `da` and then each one-character prefix: the rest of the symbol must be a unit of the table; when that unit is not prefixable the result is `PrefixNotAllowed`; otherwise the factor is multiplied by `10^exponent` (`rational::powi`, `rational::mul`) and the unit is built with `Unit::new`. No match gives `UnknownUnit`.

Source: the table comes from the SI Brochure and NIST SP 811; neither text was read. Listed as a gap.

## find_prefix

Finds a prefix row by its symbol with an exact match in `PREFIXES`; no match gives `UnknownUnit`.

Source: the SI Brochure (prefix table); not read. Listed as a gap.
