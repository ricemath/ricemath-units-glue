# MATLAB and Octave interface

## Status

The MATLAB/Octave functions are not published. There is no File Exchange upload
or public Octave package. They call the existing C library through one MEX
gateway; parsing, arithmetic and conversion stay in the Rust core.

## Build with Octave

From the repository root, with Octave 8 or newer and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-units-glue-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_unitsglue_mex.mex
```

These are the gate's Linux build commands. In Octave, from the same directory:

```octave
addpath(fullfile(pwd(), 'matlab', 'src'), ...
        fullfile(pwd(), 'matlab', 'generated'), fullfile(pwd(), 'target', 'matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target', 'matlab', 'ricemath_unitsglue_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-unitsglue');
```

`build_pkg(out_dir, mex_file)` stages the sources, generated namespace, supplied
MEX binary, DESCRIPTION, generated INDEX and both licence files under `out_dir`.
It returns `ricemath-unitsglue-0.1.0.tar.gz` there and refuses an output directory
inside the checkout. The archive contains a binary for the host Octave ABI and
platform; rebuild it for another host. `test_pkg.m` installs into a temporary
prefix and package list, loads the installed functions, calls a conversion,
uninstalls, and cleans the temporary directories with `onCleanup`.

## Build with MATLAB

Build the C static library as above. On Linux, from MATLAB at the repository root:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_units_glue_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_unitsglue_mex');
addpath(fullfile(pwd(), 'matlab', 'src'), ...
        fullfile(pwd(), 'matlab', 'generated'), fullfile(pwd(), 'target', 'matlab'));
```

Use the platform's archive name and system link flags elsewhere. The gate does
not run MATLAB: it has no MATLAB licence. MATLAB `checkcode` is an owner step
(D54). The package builder and package-install test use Octave facilities.

## API

All calls below use the namespace `ricemath.unitsglue.`. The C export column
omits the common `rm_unitsglue_` prefix. Each operation has an unsuffixed C
`double` export and a `_f32` C `float` export; the MATLAB name is shared.
For example, `product` selects `rm_unitsglue_product` or
`rm_unitsglue_product_f32`. `version` is a fixed helper with no twin.

| C export | MATLAB call | Arguments | Result fields or type |
|---|---|---|---|
| `product`, `product_f32` | `product(a, b)` | Linear unit structs | Unit |
| `quotient`, `quotient_f32` | `quotient(a, b)` | Linear unit structs | Unit |
| `power`, `power_f32` | `power(u, k)` | Linear unit, integer exponent | Unit |
| `root`, `root_f32` | `root(u, n)` | Linear unit, positive integer exact root | Unit |
| `factor_value`, `factor_value_f32` | `factor_value(u)` | Unit | Floating factor |
| `conversion`, `conversion_f32` | `conversion(from, to)` | Units with matching dimensions | Conversion |
| `convert`, `convert_f32` | `convert(value, from, to)` | Finite real value, unit structs | Floating value |
| `convert_exact`, `convert_exact_f32` | `convert_exact(value, from, to)` | Rational value, unit structs; no pi ratio | Rational |
| `format_base`, `format_base_f32` | `format_base(d, buf_cap)` | Seven `int32` exponents; optional byte capacity (111) | `uint8` column, no trailing zero |
| `symbol_of`, `symbol_of_f32` | `symbol_of(u)` | Unit equal to a table entry | Text |
| `find_unit`, `find_unit_f32` | `find_unit(symbol)` | Symbol text, including permitted prefix | Unit |
| `find_prefix`, `find_prefix_f32` | `find_prefix(symbol)` | Prefix symbol text | `symbol`, `name`, `exponent` |
| `parse_unit`, `parse_unit_f32` | `parse_unit(text)` | Unit expression text | Unit |
| `convert_text`, `convert_text_f32` | `convert_text(value, from, to)` | Finite real value, source and target text | Floating value |
| `arguments`, `arguments_f32` | `arguments(krate, function_name, variant, buf_cap)` | Three texts, row capacity | Column of Argument structs |
| `find_argument`, `find_argument_f32` | `find_argument(krate, function_name, variant, name)` | Four texts | Argument |
| `check_argument`, `check_argument_f32` | `check_argument(argument, unit)` | Argument record, caller unit | Conversion |
| `version` | `version()` | None | Version text |

A Unit has `exponents`, `factor_num`, `factor_den`, `offset_num`,
`offset_den`, `pi`, `value`. Exponents are seven
`int32` values in order kg, m, s, A, K, mol, cd. A Rational has `num` and `den`;
each is a signed 128-bit integer represented by `lo` (`uint64`) and `hi`
(`int64`), with value `hi * 2^64 + lo`. A Conversion has `ratio`, `pi`, `zero` (ratio and zero are Rationals):
`target = (source - zero) * ratio * pi^pi`. An Argument has `krate`,
`function`, `variant`, `name`, `role`, `stated`, `expression`, `unit`.
Role 0 means input, 1 means output. `value` in a Unit is output-only.

Inputs are full, real arrays. Ordinary operations expand singleton dimensions;
non-singleton dimensions must agree. Text is a character array treated as one
UTF-8 input, with no embedded NUL. `format_base` and `arguments` operate on their
whole inputs rather than broadcasting. Text broadcasts return cell arrays;
numeric and record broadcasts preserve the expanded shape.

The gateway chooses single precision when any numeric input (including a record
field) is `single`; otherwise it chooses double. Calls with only text inputs
return double-valued records. To select single precision for later operations,
set the record's `value` field to `single(record.value)`; integer limbs must
remain `uint64` and `int64`. Numeric results then have class `single` or `double`
as selected. Absolute scales with offsets are rejected as input unit structs by
the C ABI; use `convert_text` for degC/degF and `delta_degC`/`delta_degF` in
compound expressions. See [the C interface](c-api.md) for domains and limits.

With one output, `result = ricemath.unitsglue.root(u, n)` throws on failure.
The identifier is `ricemath:unitsglue:<kind_name>`, for example
`ricemath:unitsglue:invalid_input`, with Rust Display wording in the message.
With two outputs, `[result, err] = ricemath.unitsglue.root(u, n)` returns an
empty result on a core error; `err` is empty on success. A failure has `status`
(the C code), `kind_name`, `position`, `field`, `reason`, `message`, and whichever
of `expected`, `found`, `index`, `expected_value`, `found_value` the detail sets.
`position` is the zero-based C parameter position, or -1; `index` is the parser
byte offset when supplied. Gateway input/shape validation throws
`ricemath:unitsglue:invalid_input` even in the two-output form. Core kind names are
`invalid_input`, `syntax`, `unknown_unit`, `prefix_not_allowed`,
`affine_in_compound`, `dimension_mismatch`, and `no_value`.

## Bits

The MEX gateway preserves the core's floating bits in the selected precision.
It uses no MATLAB conversion formula. Exact integer limbs retain their integer
classes; converting them to double can lose information. Conversions give exact
zero at the rounded zero point. Inputs and results must be finite; required
nonzero coefficients must be normal. Subnormal results are accepted.
The replay compares f64/f32 bits, exact records, codes and error details with
the Rust fixture results. All numbers in the example are test inputs.

## Lint and tests

Run `tools/gate.sh` from the repository root. It checks generated files with
`python3 -I tools/matlab/gen_mex.py --check`, runs available `mh_style`, `mh_lint`
and `mh_metric` on `matlab/`, and checks the gateway with the available C lint
tools. It then builds the MEX gateway and replays fixtures under Octave.
The MATLAB lint exception forms are
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` and
`% mh:ignore_style -- <reason>`.

The gate supplies `RICEMATH_UNITS_GLUE_RESULTS` from the Rust fixture-results
example and invokes:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests');
exit(run_tests());
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks.
`test_docs.m` checks every listed API function, exact script text and example
output; an output mismatch names the document line. `test_pkg.m` checks package
installation and loading from an isolated temporary prefix and checks that the
source tree was not written. The Octave tests must finish in under one minute.

## Example

The following block is exactly [the example script](../matlab/examples/example.m).

```matlab
% Print five calls from different modules and one two-output error.
% Copyright (c) 2026 Kevin J. Rice
foot = ricemath.unitsglue.find_unit('ft');
fprintf('foot factor: %.12g\n', foot.value);
area = ricemath.unitsglue.power(foot, 2);
fprintf('square foot factor: %.12g\n', area.value);
metre = ricemath.unitsglue.find_unit('m');
fprintf('3 ft in m: %.12g\n', ricemath.unitsglue.convert(3, foot, metre));
base = ricemath.unitsglue.format_base(foot.exponents);
fprintf('foot base: %s\n', char(base'));
fprintf('32 degF in degC (single): %.12g\n', ...
        ricemath.unitsglue.convert_text(single(32), 'degF', 'degC'));
[result, err] = ricemath.unitsglue.root(foot, 0);
assert(isempty(result));
fprintf(['root error: status=%.12g kind_name=%s position=%.12g ', ...
         'field=%s reason=%s\n'], double(err.status), err.kind_name, ...
        err.position, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
foot factor: 0.3048
square foot factor: 0.09290304
3 ft in m: 0.9144
foot base: m
32 degF in degC (single): 0
root error: status=513 kind_name=invalid_input position=1 field=n reason=must be 1 or greater
```
