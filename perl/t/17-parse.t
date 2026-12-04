package main;

use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Fixture                   qw(read_rows float_checks exact_checks code);
use Math::RiceMath::UnitsGlue qw(Dimension Error Rational Unit
    product power parse_unit convert_text arguments find_argument check_argument);
use Math::RiceMath::UnitsGlue::Lookup;

my $U = Unit();
my $R = Rational();
my $D = Dimension();

# The unit and prefix tables come from the lookup module (read from the generated Rust table).
my ( %unit, %prefix );
$unit{ $_->symbol } = $_->unit for @{ Math::RiceMath::UnitsGlue::Lookup::units() };
for my $p ( @{ Math::RiceMath::UnitsGlue::Lookup::prefixes() } ) {
    $prefix{ $p->symbol } = $U->new( $D->DIMENSIONLESS, $R->new( 10, 1 )->checked_powi( $p->exponent ), 0 );
}

# The decoder of the spec layout of PLAN.md (item [prefix|]symbol[^int], joined by one space).
sub unit_of {
    my ($spec) = @_;
    return $U->ONE      if $spec eq '1';
    return $unit{$spec} if exists $unit{$spec};
    my $out = $U->ONE;
    for my $item ( split /[ ]/xms, $spec ) {
        my ( $pre, $rest ) = $item =~ m/\A(?:([^|]*)\|)?(.*)\z/xms;
        my ( $sym, $k ) = split /\^/xms, $rest;
        my $base = $unit{$sym};
        $base = product( $prefix{$pre}, $base ) if defined $pre;
        $out  = product( $out,          power( $base, $k // 1 ) );
    }
    return $out;
}

sub unit_text {
    my ($u) = @_;
    return join q{;}, join( q{,}, @{ $u->dimension->{exponents} } ), $u->factor->to_string,
        $u->pi, $u->offset->to_string;
}

sub fails {
    my ( $run, $code, $name ) = @_;
    my $ok  = eval { $run->(); 1 };
    my $err = $@;
    ok( !$ok, "$name throws" );
    is( ref($err) && $err->isa( Error() ) ? code($err) : "$err", $code, "$name error class" );
    return;
}

sub run_exact {
    my ($row) = @_;
    my ( $name, $args ) = ( $row->{function}, $row->{args} );
    return unit_text( parse_unit($args) ) if $name eq 'parse_unit';
    if ( $name eq 'arguments' ) {
        my $rows = arguments( split /,/xms, $args );
        return @{$rows} . q{|} . join q{,}, map { $_->name . q{:} . lc $_->role->name } @{$rows};
    }
    if ( $name eq 'find_argument' ) {
        my $a = find_argument( split /,/xms, $args );
        return join q{|}, lc $a->role->name, $a->stated, $a->expression, unit_text( $a->unit );
    }
    my ( $krate, $function, $variant, $arg, $spec ) = split /,/xms, $args, 5;
    my $c = check_argument( find_argument( $krate, $function, $variant, $arg ), unit_of($spec) );
    return join q{;}, $c->ratio->to_string, $c->pi, $c->zero->to_string;
}

my %mine  = map { $_ => 1 } qw(parse_unit arguments find_argument check_argument);
my $total = 0;

# Given an exact fixture row, when the function runs, then the text or the error code equals Rust.
for my $row ( grep { $mine{ $_->{function} } } @{ read_rows("$Bin/../../tests/fixtures/exact.tsv") } ) {
    $total++;
    my $label = "$row->{function} $row->{args}";
    if ( defined $row->{error} ) {
        fails( sub { run_exact($row) }, $row->{error}, $label );
        next;
    }
    my $text = eval { run_exact($row) };
    ok( defined $text && exact_checks( $row, $text ), "exact $label" );
}

# Given a float row, when convert_text runs, then the value is within the Rust tolerance.
for my $file (qw(values.tsv values_f32.tsv)) {
    my $f32  = $file eq 'values_f32.tsv';
    my $rows = read_rows("$Bin/../../tests/fixtures/$file");
    for my $row ( grep { $_->{function} eq 'convert_text' } @{$rows} ) {
        $total++;
        my ( $from, $to ) = split /,/xms, $row->{units}, 2;
        my $label = "$file convert_text $row->{value} $row->{units}";
        my $run   = sub { convert_text( $row->{value}, $from, $to, $f32 ? 'f32' : 'f64' ) };
        if ( defined $row->{error} ) { fails( $run, $row->{error}, $label ); next; }
        my $y = eval { $run->() };
        ok( defined $y && float_checks( $row, $y, $f32 ), $label );
    }
}

# Given edge inputs of the Rust unit tests, when the functions run, then the Rust results follow.
is( unit_text( parse_unit('kg*m/s^2') ), '1,1,-2,0,0,0,0;1/1;0;0/1', 'parse_unit newton' );
fails( sub { parse_unit('m2') },               'Syntax@1',          'parse_unit m2' );
fails( sub { parse_unit('((((((((((m))))))))))') }, 'Syntax@8',       'parse_unit 9 parentheses' );
fails( sub { parse_unit("\xC2\xB5x") },        'UnknownUnit@0',     'parse_unit micro prefix of unknown' );
my $km = convert_text( 1000, 'm', 'km' );
ok( abs( $km - 1 ) < 1e-12, 'convert_text m to km' );
fails( sub { convert_text( 9**9**9, 'm', 'km' ) }, 'InvalidInput:value', 'convert_text inf' );
fails( sub { convert_text( 1, 'zz', 'qq' ) }, 'UnknownUnit@0', 'convert_text parses from first' );
my $first = Math::RiceMath::UnitsGlue::Signature::table()->[0];
is( scalar @{ arguments( $first->krate, $first->function, $first->variant ) } > 0, 1, 'arguments run' );
is( find_argument( $first->krate, $first->function, $first->variant, $first->name )->name,
    $first->name, 'find_argument first row' );
my $map = check_argument( $first, $first->unit );
is( [ $map->ratio->to_string, $map->pi, $map->zero->to_string ], [ '1/1', 0, '0/1' ], 'check_argument same unit' );

note("Replayed parse rows: $total");
ok( $total > 0, 'rows replayed' );
done_testing;
