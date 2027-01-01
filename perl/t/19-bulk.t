package main;

use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::UnitsGlue::Lookup;
use Math::RiceMath::UnitsGlue qw(convert convert_text factor_value);
use Math::RiceMath::UnitsGlue qw(bulk_find bulk_shape call_batch call_batch_stats
    convert_table stats_merge summary_init summary_merge summary_count summary_failed
    summary_mean summary_std_dev summary_min summary_max);

# Given the bulk table, when looked up, then ids and packed shapes match the C API.
is( bulk_find('convert'),      0,   'convert id' );
is( bulk_find('convert_u'),    1,   'measured id' );
is( bulk_find('factor_value'), 2,   'factor id' );
is( bulk_find('absent'),       -1,  'unknown name' );
is( bulk_shape(0),             259, 'convert shape' );
is( bulk_shape(1),             516, 'measured shape' );
is( bulk_shape(2),             257, 'factor shape' );
is( bulk_shape(99),            -1,  'unknown shape' );

# Given an empty summary, when read, then counts are zero and optional results absent.
my $empty = summary_init();
is( summary_count($empty),   0,     'empty count' );
is( summary_failed($empty),  0,     'empty failed' );
is( summary_mean($empty),    undef, 'empty mean' );
is( summary_std_dev($empty), undef, 'empty deviation' );
is( summary_min($empty),     undef, 'empty min' );
is( summary_max($empty),     undef, 'empty max' );

sub bits { my ($x) = @_; return unpack 'H16', pack 'd>', $x; }

sub fails {
    my ( $run, $name ) = @_;
    my $ok    = eval { $run->(); 1 };
    my $error = $@;
    ok( !$ok && ref $error && $error->isa('Math::RiceMath::UnitsGlue::Error::InvalidInput'),
        $name );
    return;
}

# Given bundled plain API rows, when the bulk/table calls run, then Rust results replay.
open my $fh, '<', File::Spec->catfile( $Bin, 'fixtures', 'plain_api.tsv' ) or croak "plain API: $!";
my @lines = <$fh>;
chomp @lines;
my %replay = map { split /\t/xms, $_, 2 } @lines;
close $fh or croak "close plain API: $!";
my ( @out, @status );
@out    = (0) x 3;
@status = (0) x 3;
call_batch( 0, [ [ 310.7, -45.3, 0.77 ], [ 1, 2, 3 ], [ 2, 1, 3 ] ], [ \@out ], \@status );
my ( $values, $codes ) = $replay{'bulk_run64()'} =~ m/\[([^]]+)\],\s\[([^]]+)\]/xms;
is( \@out,    [ map { 0 + $_ } split /,\s*/xms, $values ], 'bulk result replay' );
is( \@status, [ map { 0 + $_ } split /,\s*/xms, $codes ],  'bulk status replay' );
my $table = convert_table( [ 310.7, -45.3, 0.77 ], [ 'ft', 'nope', 'in' ], 'm' );
my @counts
    = $replay{'table_run()'} =~ m/(?:converted|failed|first_failed):\s(?:Some\()?([0-9]+)/gxms;
my ( $converted, $failed, $first ) = @counts;
my ( $a, $b ) = $replay{'table_run()'} =~ m/\[([\d.]+),\sNaN,\s([\d.]+)\]/xms;
is( [ @{$table}{qw(converted failed first_failed)} ],
    [ 0 + $converted, 0 + $failed, 0 + $first ],
    'table summary replay'
);
is( [ $table->{values}[0], $table->{values}[2] ], [ 0 + $a, 0 + $b ], 'table result replay' );
ok( $table->{values}[1] != $table->{values}[1], 'failed table row is NaN' );
is( $table->{errors}[1]->kind, 'UnknownUnit', 'table retains row error' );
is( $table->{status},          [ 0, 3, 0 ],   'table error kinds' );
my $units = Math::RiceMath::UnitsGlue::Lookup::units();
my %index = map { $units->[$_]->symbol => $_ } 0 .. $#{$units};

for my $name (qw(convert convert_u factor_value)) {
    my $id = bulk_find($name);
    my @cols
        = $id == 2 ? ( [ $index{ft}, $index{m} ] )
        : $id == 1 ? ( [ 32, 68 ], [ 0, 1.8 ], [ $index{degF} ], [ $index{degC} ] )
        :            ( [ 32, 68 ], [ $index{degF} ], [ $index{degC} ] );
    my @outputs   = map { [ (0) x 2 ] } 1 .. ( $id == 1 ? 2 : 1 );
    my @row_codes = (0) x 2;
    call_batch( $id, \@cols, \@outputs, \@row_codes );
    is( \@row_codes, [ 0, 0 ], "$name broadcast statuses" );
    for my $row ( 0 .. 1 ) {
        my $plain
            = $id == 2
            ? [ factor_value( $units->[ $cols[0][$row] ]->unit ) ]
            : $id == 1 ? do {
            my $m = convert(
                { value => $cols[0][$row], std_dev => $cols[1][$row] },
                $units->[ $index{degF} ]->unit,
                $units->[ $index{degC} ]->unit
            );
            [ @{$m}{qw(value std_dev)} ];
            }
            : [ convert_text( $cols[0][$row], 'degF', 'degC' ) ];
        is( [ map { bits( $_->[$row] ) } @outputs ],
            [ map { bits($_) } @{$plain} ],
            "$name plain bits row $row"
        );
    }
}

# Given a bad row, when batch runs, then other rows succeed and failure is NaN.
my $inf = 9**9**9;
@out    = (0) x 5;
@status = (0) x 5;
call_batch(
    0,
    [   [ 1, $inf, 1, 1, 1e308 ], [ $index{m} ], [ $index{m}, $index{m}, -1, $index{s}, $index{ft} ]
    ],
    [ \@out ],
    \@status
);
is( \@status, [ 0, 1, 4, 2, 3 ], 'row status meanings' );
ok( !grep( { $_ == $_ } @out[ 1 .. 4 ] ), 'all failed outputs are NaN' );
my @dev_out    = (0);
my @value_out  = (0);
my @dev_status = (0);
call_batch(
    1,
    [ [1], [-1], [ $index{m} ], [ $index{m} ] ],
    [ \@value_out, \@dev_out ],
    \@dev_status
);
is( \@dev_status, [1], 'negative deviation fails' );
ok( $value_out[0] != $value_out[0] && $dev_out[0] != $dev_out[0], 'both measured outputs are NaN' );

# Given an invalid call, when rejected, then outputs, statuses and statistics are unchanged.
@out    = (71);
@status = (72);
my $s     = summary_init();
my $stats = [ { summary => $s } ];
for my $run (
    sub { call_batch( 99, [ [1] ],      [ \@out ], \@status ) },
    sub { call_batch( 0,  [ [1] ],      [ \@out ], \@status ) },
    sub { call_batch( 2,  [ [ 1, 2 ] ], [ \@out ], \@status ) },
    sub { call_batch( 2,  [ [1] ],      [],        \@status ) },
    sub {
        call_batch_stats( 2, [ [1] ], [ \@out ], \@status,
            { rows => 1, first_row => -1, statistics => $stats } );
    },
    sub {
        call_batch_stats(
            2,
            [ [1] ],
            [ \@out ],
            \@status,
            {   rows       => 1,
                first_row  => 0,
                statistics => [ { histogram => { low => 2, high => 1, counts => [0] } } ]
            }
        );
    },
    sub {
        call_batch_stats(
            2,
            [ [1] ],
            [ \@out ],
            \@status,
            {   rows       => 1,
                first_row  => 0,
                statistics => [ { groups => { ids => [2], summaries => [$s] } } ]
            }
        );
    }
    )
{
    fails( $run, 'bad call rejected' );
}
is( \@out,    [71],           'output unchanged' );
is( \@status, [72],           'status unchanged' );
is( $s,       summary_init(), 'statistics unchanged' );
call_batch( 2, [ [] ], [ [] ], [] );
is( convert_table( [], [], 'm' )->{converted}, 0, 'empty table' );
fails( sub { convert_table( [1], [], 'm' ) }, 'table length rejected' );
my $target_ok = eval { convert_table( [], [], 'not_a_unit' ); 1 };
ok( !$target_ok, 'empty table still validates target' );

# Given results in chunks, when statistics continue, then bits equal one ordered pass.
sub statistics {
    return {
        summary   => summary_init(),
        limits    => [ { limit => 2, below => 0, at_or_above => 0 } ],
        histogram => { low => 1, high => 4, counts => [ 0, 0, 0 ], below => 0, above => 0 },
        groups    => { ids => [ 0, 1, 0, 1, 0 ], summaries => [ summary_init(), summary_init() ] }
    };
}
my @numbers = ( 1, 2, 3, $inf, 4 );
my $whole   = statistics();
my $chunks  = statistics();
call_batch_stats( 0, [ \@numbers, [ $index{m} ], [ $index{m} ] ],
    undef, undef, { rows => 5, first_row => 0, statistics => [$whole] } );
call_batch_stats( 0, [ [ @numbers[ 0 .. 1 ] ], [ $index{m} ], [ $index{m} ] ],
    undef, undef, { rows => 2, first_row => 0, statistics => [$chunks] } );
call_batch_stats( 0, [ [ @numbers[ 2 .. 4 ] ], [ $index{m} ], [ $index{m} ] ],
    undef, undef, { rows => 3, first_row => 2, statistics => [$chunks] } );
is( $chunks, $whole, 'chunked statistics equal ordered pass' );
my $summary = $whole->{summary};
is( summary_count($summary),  4,   'summary good count' );
is( summary_failed($summary), 1,   'summary failed count' );
is( summary_mean($summary),   2.5, 'summary mean' );
ok( abs( summary_std_dev($summary) - sqrt( 5 / 3 ) ) < 1e-14, 'sample deviation' );
is( summary_min($summary), [ 0, 1 ], 'min includes global row' );
is( summary_max($summary), [ 4, 4 ], 'max includes global row' );
is( $whole->{limits}[0],   { limit => 2, below => 1, at_or_above => 3 }, 'limit counts' );
is( $whole->{histogram},
    { low => 1, high => 4, counts => [ 1, 1, 1 ], below => 0, above => 1 },
    'histogram edge rules'
);
is( summary_failed( $whole->{groups}{summaries}[1] ), 1, 'failed row counted in group' );
my $part_a = statistics();
my $part_b = statistics();
call_batch_stats( 0, [ [ @numbers[ 0 .. 1 ] ], [ $index{m} ], [ $index{m} ] ],
    undef, undef, { rows => 2, first_row => 0, statistics => [$part_a] } );
call_batch_stats( 0, [ [ @numbers[ 2 .. 4 ] ], [ $index{m} ], [ $index{m} ] ],
    undef, undef, { rows => 3, first_row => 2, statistics => [$part_b] } );
stats_merge( $part_a, $part_b );
is( $part_a, $whole, 'statistics merge equals reference for exact test numbers' );
my $tie = summary_init();
call_batch_stats( 0, [ [ 1, 4 ], [ $index{m} ], [ $index{m} ] ],
    undef, undef, { rows => 2, first_row => 20, statistics => [ { summary => $tie } ] } );
summary_merge( $tie, $summary );
is( summary_min($tie), [ 0, 1 ], 'merge min tie uses earliest row' );
is( summary_max($tie), [ 4, 4 ], 'merge max tie uses earliest row' );
is( summary_merge( summary_init(), $empty ), $empty, 'empty merge' );
my $one = summary_init();
call_batch_stats( 2, [ [0] ], undef, undef,
    { rows => 1, first_row => 0, statistics => [ { summary => $one } ] } );
is( summary_std_dev($one), undef, 'one good row has no sample deviation' );
my $copy = summary_min($one);
$copy->[1] = 100;
is( summary_min($one), [ 0, 1 ], 'getter does not expose stored array' );
my $wrong = statistics();
$wrong->{limits}[0]{limit} = 9;
fails( sub { stats_merge( $part_a, $wrong ) }, 'different limits rejected' );
is( $part_a, $whole, 'rejected merge is atomic' );

# Given replayed bulk outputs, when summarized and merged, then independent moments agree.
my ($reference)   = $replay{'bulk_run64()'} =~ m/\[([^]]+)\]/xms;
my @reference     = map { 0 + $_ } split /,\s*/xms, $reference;
my $replayed      = summary_init();
my $replayed_part = summary_init();
call_batch_stats( 0, [ [ 310.7, -45.3 ], [ 1, 2 ], [ 2, 1 ] ],
    undef, undef, { rows => 2, statistics => [ { summary => $replayed } ] } );
call_batch_stats( 0, [ [0.77], [3], [3] ],
    undef, undef, { rows => 1, first_row => 2, statistics => [ { summary => $replayed_part } ] } );
summary_merge( $replayed, $replayed_part );
my $reference_mean = 0;
$reference_mean += $_ / @reference for @reference;
my $reference_m2 = 0;
$reference_m2 += ( $_ - $reference_mean )**2 for @reference;
is( summary_count($replayed),  scalar @reference, 'replayed summary count' );
is( summary_failed($replayed), 0,                 'replayed summary failed' );
ok( abs( summary_mean($replayed) - $reference_mean ) < 1e-10, 'replayed summary mean' );
ok( abs( summary_std_dev($replayed) - sqrt( $reference_m2 / ( @reference - 1 ) ) ) < 1e-10,
    'replayed summary deviation' );
is( summary_min($replayed), [ 1, $reference[1] ], 'replayed summary min' );
is( summary_max($replayed), [ 0, $reference[0] ], 'replayed summary max' );

# Given malformed statistics anywhere, when rejected, then prior columns stay unchanged.
@out    = (71);
@status = (72);
fails(
    sub {
        call_batch_stats( 2, [ [1] ], [ \@out ], \@status,
            { rows => 1, statistics => [ { summary => summary_init(), limits => 'bad' } ] } );
    },
    'bad limits rejected'
);
fails(
    sub {
        call_batch_stats(
            2,
            [ [1] ],
            [ \@out ],
            \@status,
            {   rows       => 1,
                statistics => [
                    {   summary => summary_init(),
                        groups  => { ids => [ 0, 99 ], summaries => [ summary_init() ] }
                    }
                ]
            }
        );
    },
    'group id outside current chunk is still validated'
);
is( \@out,    [71], 'malformed statistics leave outputs unchanged' );
is( \@status, [72], 'malformed statistics leave status unchanged' );
my $bad_value_and_unit = convert_table( [$inf], ['nope'], 'm' );
is( $bad_value_and_unit->{errors}[0]->kind,
    'UnknownUnit', 'source parse error precedes value error' );
my $all_bad = summary_init();
call_batch_stats( 2, [ [-1] ], undef, undef,
    { rows => 1, statistics => [ { summary => $all_bad } ] } );
is( summary_failed($all_bad),                  1,        'all failed summary count' );
is( summary_mean($all_bad),                    undef,    'all failed mean is absent' );
is( summary_merge( summary_init(), $summary ), $summary, 'merging into empty copies all fields' );

# Given the stats replay with no requested parts, when called, then values and statuses match.
@out    = ( 0, 0 );
@status = ( 0, 0 );
call_batch_stats( 2, [ [ 0, 1 ] ],
    [ \@out ], \@status, { rows => 2, first_row => 0, statistics => [undef] } );
( $values, $codes ) = $replay{'stats_run()'} =~ m/\[([^]]+)\],\s\[([^]]+)\]/xms;
is( \@out,    [ map { 0 + $_ } split /,\s*/xms, $values ], 'stats value replay' );
is( \@status, [ map { 0 + $_ } split /,\s*/xms, $codes ],  'stats status replay' );

done_testing;
1;
