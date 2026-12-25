package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::UnitsGlue qw(convert_text convert find_unit);

# Replay of the measured rows that the Rust library computed: the file is named by
# RICEMATH_MEASURED (the gate writes it with the measured_results example).
my $path = $ENV{RICEMATH_MEASURED} // q{};
if ( $path eq q{} ) { die "RICEMATH_MEASURED names the file measured_results.tsv\n"; }
open my $fh, '<', $path or die "measured rows $path: $!\n";
my @lines = <$fh>;
close $fh or die "measured rows close: $!\n";
chomp @lines;
my $end = pop @lines;
is( $end, 'END ' . scalar @lines, 'the row count agrees with the END line' );
ok( @lines > 1000, 'there are many rows' );

sub from_hex { my ($hex) = @_; return unpack 'd>',  pack 'H16', $hex; }
sub bits     { my ($x)   = @_; return unpack 'H16', pack 'd>',  $x; }

# The Perl port parses every unit text again, so a replay of every fifth row keeps the run short.
my ( $good, $bad, $seen ) = ( 0, 0, 0 );
for my $line (@lines) {
    $seen++;
    next if $seen % 5 && $line !~ m/\terr:/xms;
    my ( undef, $from, $to, $value, $dev, $status, $want_value, $want_dev ) = split /\t/xms, $line;
    my $in = { value => from_hex($value), std_dev => from_hex($dev) };
    if ( $status eq 'ok' ) {
        my $got  = convert_text( $in, $from, $to );
        my $same = bits( $got->{value} ) eq $want_value && bits( $got->{std_dev} ) eq $want_dev;
        $same ? $good++ : fail("row differs: $line");
    }
    else {
        my $ok = !eval { convert_text( $in, $from, $to ); 1 } && "$@" =~ m/std_dev/xms;
        $ok ? $bad++ : fail("error row: $line");
    }
}
ok( $good > 200 && $bad == 3, "rows replay with equal bits ($good ok, $bad errors)" );

is( convert_text( 2.5, 'km', 'm' ), 2500, 'the plain call is unchanged' );

my $exact = convert_text( { value => 68, std_dev => 0 }, 'degF', 'degC' );
is( $exact->{std_dev}, 0, 'std_dev 0 is exact' );
is( bits( $exact->{value} ),
    bits( convert_text( 68, 'degF', 'degC' ) ),
    'the value has the plain bits'
);

my $diff = convert_text( { value => 68, std_dev => 1.8 }, 'degF', 'degC' );
ok( abs( $diff->{std_dev} - 1 ) < 1e-12 && abs( $diff->{value} - 20 ) < 1e-12,
    'temperature difference' );
my $kelvin = convert_text( { value => 25, std_dev => 0.3 }, 'degC', 'K' );
ok( abs( $kelvin->{std_dev} - 0.3 ) < 1e-12, 'no offset is added to std_dev' );

my $units = convert( { value => 2, std_dev => 0.5 }, find_unit('km'), find_unit('m') );
is( $units, { value => 2000, std_dev => 500 }, 'convert takes units' );

my $inf = 9**9**9;
for my $dev ( -1, $inf, -$inf, $inf - $inf ) {
    my $died = !eval { convert_text( { value => 1, std_dev => $dev }, 'm', 'km' ); 1 };
    ok( $died && "$@" =~ m/std_dev/xms, "std_dev $dev is an error that names std_dev" );
}

done_testing;
1;
