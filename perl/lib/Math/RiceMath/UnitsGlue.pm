package Math::RiceMath::UnitsGlue;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
use Math::RiceMath::UnitsGlue::Error;
use Math::RiceMath::UnitsGlue::Dimension;
use Math::RiceMath::UnitsGlue::Rational;
use Math::RiceMath::UnitsGlue::Unit;
use Math::RiceMath::UnitsGlue::Table;
use Math::RiceMath::UnitsGlue::Algebra;
use Math::RiceMath::UnitsGlue::Convert;
use Math::RiceMath::UnitsGlue::Lookup;
use Math::RiceMath::UnitsGlue::Format;
use Math::RiceMath::UnitsGlue::Parse;
use Math::RiceMath::UnitsGlue::Signature;
our @EXPORT_OK = qw(Error Dimension Rational Unit Conversion UnitDef Prefix Argument Kind Role
    product quotient power root factor_value conversion
    convert convert_exact format_base symbol_of find_unit find_prefix
    parse_unit convert_text arguments find_argument check_argument);

my $ALG = 'Math::RiceMath::UnitsGlue::Algebra';
my $CNV = 'Math::RiceMath::UnitsGlue::Convert';
my $FMT = 'Math::RiceMath::UnitsGlue::Format';
my $LKP = 'Math::RiceMath::UnitsGlue::Lookup';
my $PRS = 'Math::RiceMath::UnitsGlue::Parse';
my $SIG = 'Math::RiceMath::UnitsGlue::Signature';

sub parse_unit     { return $PRS->can('parse_unit')->(@_); }
sub convert_text   { return $PRS->can('convert_text')->(@_); }
sub arguments      { return $SIG->can('arguments')->(@_); }
sub find_argument  { return $SIG->can('find_argument')->(@_); }
sub check_argument { return $SIG->can('check_argument')->(@_); }

sub convert       { return $CNV->can('convert')->(@_); }
sub convert_exact { return $CNV->can('convert_exact')->(@_); }
sub format_base   { return $FMT->can('format_base')->(@_); }
sub symbol_of     { return $FMT->can('symbol_of')->(@_); }
sub find_unit     { return $LKP->can('find_unit')->(@_); }
sub find_prefix   { return $LKP->can('find_prefix')->(@_); }

sub product      { return $ALG->can('product')->(@_); }
sub quotient     { return $ALG->can('quotient')->(@_); }
sub power        { return $ALG->can('power')->(@_); }
sub root         { return $ALG->can('root')->(@_); }
sub factor_value { return $ALG->can('factor_value')->(@_); }
sub conversion   { return $ALG->can('conversion')->(@_); }

sub Error ()      { return 'Math::RiceMath::UnitsGlue::Error'; }
sub Dimension ()  { return 'Math::RiceMath::UnitsGlue::Dimension'; }
sub Rational ()   { return 'Math::RiceMath::UnitsGlue::Rational'; }
sub Unit ()       { return 'Math::RiceMath::UnitsGlue::Unit'; }
sub Conversion () { return 'Math::RiceMath::UnitsGlue::Conversion'; }
sub UnitDef ()    { return 'Math::RiceMath::UnitsGlue::UnitDef'; }
sub Prefix ()     { return 'Math::RiceMath::UnitsGlue::Prefix'; }
sub Argument ()   { return 'Math::RiceMath::UnitsGlue::Argument'; }
sub Kind ()       { return 'Math::RiceMath::UnitsGlue::Kind'; }
sub Role ()       { return 'Math::RiceMath::UnitsGlue::Role'; }

1;

__END__

=head1 NAME

Math::RiceMath::UnitsGlue - pure-Perl port of the ricemath units glue functions

=head1 SYNOPSIS

    use Math::RiceMath::UnitsGlue ();
    print $Math::RiceMath::UnitsGlue::VERSION, "\n";

=head1 DESCRIPTION

This dist is a pure-Perl port of the public functions of the units glue
crate. It needs no compiler and no module outside the Perl core.
C<Error> and C<Dimension> are optional exports returning the corresponding
class names. See L<Math::RiceMath::UnitsGlue::Error> for typed exceptions and
L<Math::RiceMath::UnitsGlue::Dimension> for checked SI exponent arithmetic.
C<Rational> returns the class name of L<Math::RiceMath::UnitsGlue::Rational>
for exact reduced rationals. C<Unit>, C<Conversion>, C<UnitDef>, C<Prefix>,
C<Argument>, C<Kind> and C<Role> return the class names of
L<Math::RiceMath::UnitsGlue::Unit> and L<Math::RiceMath::UnitsGlue::Table>.

C<product>, C<quotient>, C<power>, C<root>, C<factor_value> and C<conversion>
are the functions of L<Math::RiceMath::UnitsGlue::Algebra>, exported on request.

C<convert> and C<convert_exact> are the functions of
L<Math::RiceMath::UnitsGlue::Convert>, C<format_base> and C<symbol_of> of
L<Math::RiceMath::UnitsGlue::Format>, and C<find_unit> and C<find_prefix> of
L<Math::RiceMath::UnitsGlue::Lookup>, exported on request.

C<parse_unit> and C<convert_text> are the functions of
L<Math::RiceMath::UnitsGlue::Parse>, and C<arguments>, C<find_argument> and
C<check_argument> of L<Math::RiceMath::UnitsGlue::Signature>, exported on request.

=head1 LICENSE

MIT OR Apache-2.0

=cut
