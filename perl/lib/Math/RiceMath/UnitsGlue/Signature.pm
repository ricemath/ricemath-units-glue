package Math::RiceMath::UnitsGlue::Signature;

use strict;
use warnings;
use Carp qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::UnitsGlue::Error;
use Math::RiceMath::UnitsGlue::Dimension;
use Math::RiceMath::UnitsGlue::Rational;
use Math::RiceMath::UnitsGlue::Unit;
use Math::RiceMath::UnitsGlue::Table;
use Math::RiceMath::UnitsGlue::Algebra;

my $ERR  = 'Math::RiceMath::UnitsGlue::Error';
my $RAT  = 'Math::RiceMath::UnitsGlue::Rational';
my $UNIT = 'Math::RiceMath::UnitsGlue::Unit';
my $DIM  = 'Math::RiceMath::UnitsGlue::Dimension';

# The generated Rust table is the one source of the rows; no row is typed in this file.
my $TABLE = File::Spec->catfile( dirname(__FILE__), ( File::Spec->updir ) x 5,
    'src', 'generated', 'signatures.rs' );
my @ROWS;

my $RAW  = qr{Rational::raw\(([-\d_]+),\s([\d_]+)\)}xms;
my $HEAD = qr{Argument\s\{\skrate:\s"([^"]+)",\sfunction:\s"([^"]+)",\svariant:\s"([^"]+)",}xms;
my $MID  = qr{\srole:\sRole::(\w+),\sname:\s"([^"]+)",\sstated:\s"([^"]*)",\sexpression:\s"([^"]*)",}xms;
my $BODY = qr{\sunit:\sUnit::from_parts\(Dimension::new\(([^)]*)\),\s$RAW,\s(-?\d+),\s$RAW,}xms;
my $BITS = qr{\sf64::from_bits\(0x([0-9a-f_]+)\)}xms;
my $ROW  = qr{$HEAD$MID$BODY$BITS}xms;

sub _row {
    my ( $krate, $function, $variant, $role, $name, $stated, $expr, $dims, $n, $d, $pi, $on, $od, $hex )
        = @_;
    tr/_//d for $hex, $n, $d, $on, $od;
    my $unit = $UNIT->from_parts(
        $DIM->new( split /,\s*/xms, $dims ),
        $RAT->new( $n,  $d ),
        $pi, $RAT->new( $on, $od ),
        unpack( 'd>', pack( 'H16', $hex ) )
    );
    return Math::RiceMath::UnitsGlue::Argument->new(
        krate => $krate, function => $function, variant => $variant,
        role  => Math::RiceMath::UnitsGlue::Role->new($role),
        name  => $name,  stated   => $stated,   expression => $expr, unit => $unit
    );
}

sub load_table {
    my ($path) = @_;
    open my $fh, '<', $path or croak "signature table $path: $!";
    my @lines = <$fh>;
    close $fh or croak "signature table close: $!";
    @ROWS = ();
    for my $line (@lines) {
        my @m = $line =~ $ROW or next;
        push @ROWS, _row(@m);
    }
    return scalar @ROWS;
}

sub table { load_table($TABLE) if !@ROWS; return \@ROWS; }

sub _invalid {
    my ($name) = @_;
    return "${ERR}::InvalidInput"->new( name => $name, reason => 'not in the signature table' )->throw;
}

sub arguments {
    my ( $krate, $function, $variant ) = @_;
    my $rows = table();
    _invalid('krate') if !grep { $_->krate eq $krate } @{$rows};
    _invalid('function') if !grep { $_->krate eq $krate && $_->function eq $function } @{$rows};
    my @at = grep {
        my $r = $rows->[$_];
        $r->krate eq $krate && $r->function eq $function && $r->variant eq $variant
    } 0 .. $#{$rows};
    _invalid('variant') if !@at;
    return [ @{$rows}[ $at[0] .. $at[-1] ] ];
}

sub find_argument {
    my ( $krate, $function, $variant, $name ) = @_;
    my ($row) = grep { $_->name eq $name } @{ arguments( $krate, $function, $variant ) };
    return $row // _invalid('name');
}

sub check_argument {
    my ( $argument, $unit ) = @_;
    return Math::RiceMath::UnitsGlue::Algebra::conversion( $unit, $argument->unit );
}

1;

__END__

=head1 NAME

Math::RiceMath::UnitsGlue::Signature - the units that other specs state for function arguments

=head1 SYNOPSIS

    my $row = Math::RiceMath::UnitsGlue::Signature::find_argument(
        'ricemath-psychro', 'sat_vap_pres', 'si', 't_dry_bulb' );

=head1 DESCRIPTION

A port of the Rust module C<signature>. C<arguments(krate, function, variant)>
returns an array reference of the C<Argument> rows of that run, in table order.
It throws C<InvalidInput> with the name C<krate>, then C<function>, then
C<variant>. C<find_argument(krate, function, variant, name)> returns the first
row with that name, or throws the errors of C<arguments> and then
C<InvalidInput> (C<name>). C<check_argument(argument, unit)> returns the
C<Conversion> from C<unit> to the stated unit of the argument, or throws
C<DimensionMismatch> or C<NoValue>. C<table()> returns all rows read from
C<src/generated/signatures.rs>; C<load_table(path)> reads another copy.

=cut
