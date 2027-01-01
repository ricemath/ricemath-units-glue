# Math::RiceMath::UnitsGlue

This pure-Perl module converts units and checks dimensions.
It provides exact rational arithmetic, unit algebra, and a unit parser.
It also checks the units of function arguments against bundled signature tables.
It requires Perl 5.20 or later. It needs no compiler.

Install with:

```sh
cpanm Math::RiceMath::UnitsGlue
```

Convert a length:

```perl
use strict;
use warnings;
use Math::RiceMath::UnitsGlue qw(convert_text);

my $metres = convert_text(3, 'ft', 'm');
printf "3 ft = %.4f m\n", $metres;
```

The result is `3 ft = 0.9144 m`.
Read the [Perl guide](https://github.com/ricemath/ricemath-units-glue/blob/HEAD/docs/perl.md)
for the API and more examples.

Column APIs: `bulk_find`, `bulk_shape`, `call_batch`, `call_batch_stats` and
`convert_table`. Running summaries: `summary_init`, `summary_merge`,
`summary_count`, `summary_failed`, `summary_mean`, `summary_std_dev`,
`summary_min` and `summary_max`. `stats_merge` combines column statistics.
Import these names from `Math::RiceMath::UnitsGlue` as needed.

`call_batch($id, $inputs, $outputs, $status)` uses array references for columns.
Input columns have one element (broadcast) or one per row; each output and the
status array has one per row. Unit inputs are zero-based indices in
`Math::RiceMath::UnitsGlue::Lookup::units()`. Bulk ids and packed shapes match
the C API: `convert` is 0 (3 inputs, 1 output), `convert_u` is 1 (4 inputs,
2 outputs), and `factor_value` is 2 (1 input, 1 output).

`call_batch_stats($id, $inputs, $outputs, $status, $options)` also takes
`{ rows => $count, first_row => $offset, statistics => \@stats }`. The offset
defaults to zero, and rows defaults to the status length. Outputs and status
can be `undef` when only statistics are wanted. Each result's statistics entry
is `undef` or a hash with any of these parts:

```perl
{
    summary => summary_init(),
    limits => [{ limit => 10, below => 0, at_or_above => 0 }],
    histogram => { low => 0, high => 20, counts => [0, 0], below => 0, above => 0 },
    groups => { ids => [0, 1], summaries => [summary_init(), summary_init()] },
}
```

Groups use row numbers in the whole input, including `first_row`. Failed rows
count in summaries and groups and are excluded from other statistics.
Histogram bins include their lower edge and exclude their upper edge; a value
at `high` counts in `above`. `summary_std_dev` returns the sample deviation
(divisor count minus one). Optional summary results are `undef` when empty;
standard deviation is also `undef` for one good row. Min and max return
`[row, value]`. Reuse records across chunks, or merge matching records with
`stats_merge($into, $other)`. Merging can change final mean and deviation bits.
Invalid calls throw `InvalidInput` before outputs or statistics change.

`convert_table($values, $from_units, $to_unit)` returns a hash with `values`,
`errors`, `status`, `converted`, `failed`, `first_failed`, and `dimension`.
Failed rows have NaN and an Error object; successful rows have `undef` errors.
`status` holds the C error kind, `first_failed` is zero-based or `undef`, and
`dimension` is a Dimension object. The target is checked even for empty input.

To test a source distribution, run `perl Makefile.PL`.
Then run `make test`. Tests require Test2::V0.
No network access is used by the build or tests.

Copyright (c) 2026 Kevin J. Rice.
Use this module under the MIT OR Apache-2.0 license.
See `LICENSE` for both license texts and the notices.
