package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::UnitsGlue qw(bulk_find bulk_shape call_batch call_batch_stats
    convert_table stats_merge summary_init summary_merge summary_count summary_failed
    summary_mean summary_std_dev summary_min summary_max);

# Given the bulk table, when looked up, then ids and packed shapes match the C API.
is( bulk_find('convert'), 0, 'convert id' );
is( bulk_find('convert_u'), 1, 'measured id' );
is( bulk_find('factor_value'), 2, 'factor id' );
is( bulk_find('absent'), -1, 'unknown name' );
is( bulk_shape(0), 259, 'convert shape' );
is( bulk_shape(1), 516, 'measured shape' );
is( bulk_shape(2), 257, 'factor shape' );
is( bulk_shape(99), -1, 'unknown shape' );

# Given an empty summary, when read, then counts are zero and optional results absent.
my $empty = summary_init();
is( summary_count($empty), 0, 'empty count' );
is( summary_failed($empty), 0, 'empty failed' );
is( summary_mean($empty), undef, 'empty mean' );
is( summary_std_dev($empty), undef, 'empty deviation' );
is( summary_min($empty), undef, 'empty min' );
is( summary_max($empty), undef, 'empty max' );

done_testing;
1;
