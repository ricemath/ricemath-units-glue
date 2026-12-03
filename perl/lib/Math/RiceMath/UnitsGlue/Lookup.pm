package Math::RiceMath::UnitsGlue::Lookup;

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

my $ERR  = 'Math::RiceMath::UnitsGlue::Error';
my $RAT  = 'Math::RiceMath::UnitsGlue::Rational';
my $UNIT = 'Math::RiceMath::UnitsGlue::Unit';
my $DIM  = 'Math::RiceMath::UnitsGlue::Dimension';

# The generated Rust table is the one source of the rows; no row is typed in this file.
my $TABLE = File::Spec->catfile( dirname(__FILE__), ( File::Spec->updir ) x 5,
    'src', 'generated', 'units.rs' );
my ( @UNITS, @PREFIXES );

my $RAW    = qr{Rational::raw\(([-\d_]+),\s([\d_]+)\)}xms;
my $HEAD   = qr{symbol:\s"([^"]+)",\sname:\s"([^"]*)",\skind:\sKind::(\w+),\sprefixable:\s(true|false),}xms;
my $BODY   = qr{\sunit:\sUnit::from_parts\(Dimension::new\(([^)]*)\),\s$RAW,\s(-?\d+),\s$RAW,}xms;
my $BITS   = qr{\sf64::from_bits\(0x([0-9a-f_]+)\)}xms;
my $UNITRE = qr{$HEAD$BODY$BITS}xms;
my $PREFRE = qr{Prefix\s\{\ssymbol:\s"([^"]+)",\sname:\s"([^"]+)",\sexponent:\s(-?\d+)}xms;

sub _unit_row {
    my @m = @_;
    my ( $sym, $name, $kind, $pre, $dims, $n, $d, $pi, $on, $od, $hex ) = @m;
    tr/_//d for $hex, $n, $d, $on, $od;
    my $unit = $UNIT->from_parts(
        $DIM->new( split /,\s*/xms, $dims ),
        $RAT->new( $n,  $d ),
        $pi, $RAT->new( $on, $od ),
        unpack( 'd>', pack( 'H16', $hex ) )
    );
    return Math::RiceMath::UnitsGlue::UnitDef->new(
        symbol     => $sym,
        name       => $name,
        kind       => Math::RiceMath::UnitsGlue::Kind->new($kind),
        prefixable => $pre eq 'true' ? 1 : 0,
        unit       => $unit
    );
}

sub load_tables {
    my ($path) = @_;
    open my $fh, '<', $path or croak "unit table $path: $!";
    my @lines = <$fh>;
    close $fh or croak "unit table close: $!";
    ( @UNITS, @PREFIXES ) = ();
    for my $line (@lines) {
        if ( my @m = $line =~ $UNITRE ) { push @UNITS, _unit_row(@m); }
        elsif ( $line =~ $PREFRE ) {
            push @PREFIXES,
                Math::RiceMath::UnitsGlue::Prefix->new( symbol => $1, name => $2, exponent => $3 );
        }
    }
    return scalar @UNITS;
}

sub units    { load_tables($TABLE) if !@UNITS; return \@UNITS; }
sub prefixes { load_tables($TABLE) if !@UNITS; return \@PREFIXES; }

sub _one_char {
    my ($text) = @_;
    my $copy = $text;
    utf8::decode($copy);
    return length($copy) == 1;
}

sub _from_prefix {
    my ( $row, $prefix ) = @_;
    $ERR->can('new') or croak 'Error class missing';
    "${ERR}::PrefixNotAllowed"->new( position => 0 )->throw if !$row->prefixable;
    my $scale  = $RAT->new( 10, 1 )->checked_powi( $prefix->exponent );
    my $factor = $row->unit->factor->checked_mul($scale);
    return $UNIT->new( $row->unit->dimension, $factor, $row->unit->pi );
}

sub find_unit {
    my ($symbol) = @_;
    my ($exact) = grep { $_->symbol eq $symbol } @{ units() };
    return $exact->unit if $exact;
    my @order = ( ( grep { $_->symbol eq 'da' } @{ prefixes() } ),
        grep { _one_char( $_->symbol ) } @{ prefixes() } );
    for my $prefix (@order) {
        my $p = $prefix->symbol;
        next if length($symbol) <= length($p) || index( $symbol, $p ) != 0;
        my $rest = substr $symbol, length $p;
        my ($row) = grep { $_->symbol eq $rest } @{ units() };
        return _from_prefix( $row, $prefix ) if $row;
    }
    return "${ERR}::UnknownUnit"->new( position => 0 )->throw;
}

sub find_prefix {
    my ($symbol) = @_;
    my ($row) = grep { $_->symbol eq $symbol } @{ prefixes() };
    return $row if $row;
    return "${ERR}::UnknownUnit"->new( position => 0 )->throw;
}

1;

__END__

=head1 NAME

Math::RiceMath::UnitsGlue::Lookup - find a unit symbol or an SI prefix in the tables

=head1 SYNOPSIS

    my $km = Math::RiceMath::UnitsGlue::Lookup::find_unit('km');

=head1 DESCRIPTION

A port of the Rust module C<lookup>. C<find_unit(symbol)> returns the unit of
a table row with exactly this symbol (case-sensitive); else it tries C<da>,
then each one-character prefix, and the rest must be a table symbol. It throws
C<PrefixNotAllowed> (position 0) for a unit that takes no prefix and
C<UnknownUnit> (position 0) otherwise, also for the empty symbol; C<NoValue>
when the exact factor leaves its integer type. C<find_prefix(symbol)> returns
the C<Prefix> row with exactly this symbol or throws C<UnknownUnit>.

The rows are read once from the generated table C<src/generated/units.rs> of
the repository. C<units()> and C<prefixes()> return array references of
C<UnitDef> and C<Prefix> rows in table order. C<load_tables(path)> reads
another copy of the generated table and returns the number of unit rows.

=cut
