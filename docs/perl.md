# Perl interface

## Status

`Math::RiceMath::UnitsGlue` version 0.1.1 in `perl/` is not on CPAN.
Nothing is published. Its runtime dependencies are all Perl core modules;
Test2::V0 is needed only for tests.

## Why this route

This is a pure-Perl port: no compiler, shared library, XS extension or FFI is
needed. Exact arithmetic uses core Math::BigInt; floating operations follow the
Rust method, with explicit single-precision rounding for `f32`.

The distribution includes copies of the generated unit, prefix, and signature
tables. Tests use bundled fixtures. The source tarball builds and tests outside
the repository without network access.

## Install

Install the published package with `cpanm Math::RiceMath::UnitsGlue`. See the [MetaCPAN package page](https://metacpan.org/pod/Math::RiceMath::UnitsGlue).

To use the source checkout, Perl 5.20 or later is required. From the repository root:

```sh
perl -Iperl/lib perl/examples/example.pl
```

For an application run from the checkout, add `perl/lib` to its module search
path (`-Iperl/lib` or `PERL5LIB=perl/lib`). There is no build step for use from
the checkout. Import only the functions needed:
`use Math::RiceMath::UnitsGlue qw(convert_text);`.
The package version is `$Math::RiceMath::UnitsGlue::VERSION`.

## API

Nothing is exported by default. The tables below cover every `@EXPORT_OK`
name. Operations are ordinary functions; type-name exports are zero-argument
functions returning fully qualified class names for method calls such as
`Rational->new(3, 2)`.

`type` is optional and is either `'f64'` (default) or `'f32'`; both results are
Perl scalars. There are no separate `_f32` function names. Inputs must be finite;
nonzero conversion coefficients must be normal in the selected precision.
Exact arithmetic retains the Rust integer limits, even with Math::BigInt.

| Function | Arguments | Result |
|---|---|---|
| `product` | `a, b`: linear Unit objects | Product Unit |
| `quotient` | `a, b`: linear Unit objects | Quotient Unit |
| `power` | `u`: linear Unit, `k`: integer | Unit raised to `k` |
| `root` | `u`: linear Unit, `n`: integer at least 1 | Exact root Unit; fails if any root is inexact |
| `factor_value` | `u`: Unit, optional `type` | Floating factor |
| `conversion` | `from, to`: Units of equal dimension | Exact Conversion |
| `convert` | `value`: number, `from, to`: Units, optional `type` | Converted number |
| `convert_exact` | `value`: Rational, `from, to`: Units | Rational; rejects a nonzero pi power |
| `format_base` | `d`: Dimension, `buf`: scalar reference | Base-unit text; also writes the buffer prefix |
| `symbol_of` | `u`: Unit equal to a table row | First matching symbol |
| `find_unit` | `symbol`: case-sensitive text | Unit, including permitted prefixes |
| `find_prefix` | `symbol`: prefix text | Prefix row |
| `parse_unit` | `text`: unit expression | Unit |
| `convert_text` | `value`: number, `from, to`: unit text, optional `type` | Converted number |
| `arguments` | `krate, function, variant`: exact names | Array reference of Argument rows |
| `find_argument` | `krate, function, variant, name`: exact names | Argument row |
| `check_argument` | `argument`: Argument, `unit`: caller Unit | Conversion from caller to stated unit |

| Type-name function | Arguments | Result and class interface |
|---|---|---|
| `Error` | None | Error class name; typed subclasses described below |
| `Dimension` | None | Dimension class name; seven SI exponents |
| `Rational` | None | Rational class name; reduced exact fraction |
| `Unit` | None | Unit class name; dimension, factor, pi power, offset, value |
| `Conversion` | None | Conversion class name; ratio, pi power and source zero point |
| `UnitDef` | None | UnitDef class name; symbol, name, kind, prefixable, unit |
| `Prefix` | None | Prefix class name; symbol, name, exponent |
| `Argument` | None | Argument class name; krate, function, variant, role, name, stated, expression, unit |
| `Kind` | None | Kind class name; SiBase, SiDerived, SiAccepted, Customary or Temperature |
| `Role` | None | Role class name; Input or Output |

Objects provide the following constructors and methods. Row accessors return
the fields listed above; returned objects are Perl objects, not frozen records.

| Class | Constructors / methods (arguments) | Result |
|---|---|---|
| Dimension | `new(m,l,t,i,theta,n,j)`; no arguments gives zero | Dimension in kg, m, s, A, K, mol, cd order |
| Dimension | `DIMENSIONLESS`, `MASS`, `LENGTH`, `TIME`, `CURRENT`, `TEMPERATURE`, `AMOUNT`, `LUMINOUS_INTENSITY`, `AREA`, `VOLUME`, `SPEED`, `FORCE`, `PRESSURE`, `ENERGY`, `POWER` | Fresh named dimension |
| Dimension | `BASE_COUNT`, `BASE_UNITS` | 7; fresh symbol array reference |
| Dimension | `is_dimensionless` | Boolean |
| Dimension | `mul(other)`, `div(other)`, `powi(p)`, `pow_ratio(p,q)` | New Dimension; rational powers must be integral, `q != 0` |
| Rational | `new(num,den)` (defaults 0,1), `from_int(n)`, `ZERO`, `ONE` | Reduced Rational, positive denominator |
| Rational | `numer`, `denom`, `to_string` | Integer text; fraction text `num/den` |
| Rational | `is_zero`, `is_positive` | Boolean |
| Rational | `checked_mul(other)`, `checked_div(other)`, `checked_sub(other)`, `checked_powi(k)`, `recip` | New Rational |
| Rational | `to_f64`, `to_f32` | Nearest float, ties to even; undef outside supported range |
| Unit | `new(dimension,factor,pi)` | Linear Unit, positive factor and normal f64 value |
| Unit | `ONE`, `from_parts(dimension,factor,pi,offset,value)` | Dimensionless Unit; stored-field Unit |
| Unit | `dimension`, `factor`, `pi`, `offset`, `value`, `is_affine` | Stored field; affine Boolean |
| Conversion | `new(ratio,pi,zero)`; `ratio`, `pi`, `zero` | Conversion; stored fields |
| UnitDef, Prefix, Argument | `new(%fields)`; accessor named for each field | Row; field value |
| Kind | `new(name)`, `name`, `names` | Kind; name; list of allowed names |
| Role | `new(name)`, `Input`, `Output`, `name` | Role; named Role; name |
| Error and subclasses | `new(%fields)`, `kind`, `name`, `reason`, `position`, `from`, `to`, `message`, `throw` | Error; field; display text; throws object |

Pass large exact integers as strings to avoid prior rounding by Perl. Rational
numerators and denominators are limited to magnitude `2**127 - 1`. Dimension
operations check i32 limits. A unit maps `v` to SI as
`(v + offset) * factor * pi**pi`; a Conversion maps a source value as
`(value - zero) * ratio * pi**pi`.

For `format_base`, provide a scalar with enough bytes, for example
`my $buf = "\0" x 64; format_base($dimension, \$buf)`.
The function returns the text, writes its prefix into the buffer and preserves
the remaining bytes. A short buffer throws InvalidInput.

The parser accepts explicit `*`, `/`, `^` with signed integer exponents,
parentheses, `1`, and ASCII spaces around tokens. Products and quotients are
left associative. Exponent magnitude is at most 99, nesting at most eight.
Unit pi powers have magnitude at most four, conversion pi powers at most eight.
Use `degC` and `degF` alone for absolute temperatures; use `delta_degC` and
`delta_degF` in compounds. `K` and `degR` are linear. Symbols and prefixes are
case sensitive; both `u` and `µ` denote micro.

The signature table contains only units stated in source specs, currently
psychro `si` and `ip` rows. For example, use the exact names
`ricemath-psychro`, `calc_from_rel_hum`, `si`, `t_dry_bulb` with `find_argument`.
This checks units and does not run the named function.

## Errors

Operations throw objects derived from `Math::RiceMath::UnitsGlue::Error`.
Catch with `eval`, save `$@` immediately, check `blessed` and `->isa`, then read
the fields. See the runnable example below. Stringification calls `message`.
Absent fields return undef. These errors are not C status codes.

| Subclass suffix under `Math::RiceMath::UnitsGlue::Error::` | Fields | Cause |
|---|---|---|
| InvalidInput | name, reason | Invalid value, affine algebra, inexact root, missing signature, short buffer or unmatched symbol |
| Syntax | position, reason | Invalid expression, excessive exponent or nesting |
| UnknownUnit | position | Unknown symbol or prefix |
| PrefixNotAllowed | position | Prefix on a unit that refuses it |
| AffineInCompound | position | Absolute temperature inside an expression |
| DimensionMismatch | from, to (Dimension objects) | Incompatible conversion dimensions |
| NoValue | reason | Integer overflow, pi limit or unrepresentable result |

Every error has `kind` (the subclass suffix). Parser positions are zero-based
UTF-8 byte offsets, not character indices. Constructors of Kind and Role reject
unknown names with plain string exceptions; table-file I/O failures also use
ordinary Perl exceptions.

## Lint and tests

Run all checks from the repository root with `nice -n 10 tools/gate.sh`.
The gate's Perl steps are:

1. `perl -Iperl/lib -c` for every `.pm`, `.t`, `.pl` and `Makefile.PL`;
   `podchecker` for modules when available.
2. `perlcritic --profile perl/.perlcriticrc --severity 3` for those files,
   when perlcritic is usable.
3. `perltidy --profile=perl/.perltidyrc -st` compared with each source,
   when perltidy is usable.
4. `prove -I perl/lib -r perl/t` when Test2::V0 is available.

Lint exceptions use only `## no critic (Policy::Name) -- reason`, with a
specific policy and a reason. The gate checks that syntax. No runtime
non-core dependency is added. The optional lint tools and Test2::V0 must be
installed separately to run their steps; the gate reports skipped steps.

`perl/t/20-docs.t` compares the script with the Perl block, verifies export
coverage, and compares every output line with its document line number.
`perl/t/21-dist.t` copies the MANIFEST entries into a temporary directory outside
the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and
checks every manifest entry and the CPAN metadata in the tarball.
It unpacks the tarball in a second temporary directory and runs `make test`. It skips with a reason if `make`
is missing. File::Temp cleans the copy; no dist artifact is written here.
The checks do not upload anything. Replay tests under `perl/t/` use bundled fixtures.
Checkout tests compare bundled data with the generated repository files.

## Example

[The example script](../perl/examples/example.pl) prints lookup, algebra, exact
conversion, temperature and base-format results, then catches a typed root
error. Numbers are example inputs. Both code and output are checked by the
gate's prove step.

```perl
package main;

use strict;
use warnings;
use Scalar::Util              qw(blessed);
use Carp                      qw(croak);
use Math::RiceMath::UnitsGlue qw(find_unit power convert_exact Rational convert_text
    parse_unit format_base root);

my $foot = find_unit('ft');
printf "foot factor: %.8g\n",        $foot->value;
printf "square foot factor: %.8g\n", power( $foot, 2 )->value;
my $exact = convert_exact( Rational->from_int(3), $foot, find_unit('m') );
printf "3 ft in m (exact): %s\n",       $exact->to_string;
printf "32 degF in degC (f32): %.8g\n", convert_text( 32, 'degF', 'degC', 'f32' );
my $force  = parse_unit('kg*m/s^2');
my $buffer = "\0" x 32;
printf "force base: %s\n", format_base( $force->dimension, \$buffer );

my $ok    = eval { root( $foot, 0 ); 1 };
my $error = $@;
croak 'expected InvalidInput' if $ok;
if ( blessed($error) && $error->isa('Math::RiceMath::UnitsGlue::Error::InvalidInput') ) {
    printf "root error: %s field=%s reason=%s\n", $error->kind, $error->name, $error->reason;
}
else { croak $error; }

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
foot factor: 0.3048
square foot factor: 0.09290304
3 ft in m (exact): 1143/1250
32 degF in degC (f32): 0
force base: kg*m*s^-2
root error: InvalidInput field=n reason=must be 1 or greater
```
