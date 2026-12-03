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
our @EXPORT_OK = qw(Error Dimension Rational Unit Conversion UnitDef Prefix Argument Kind Role
    product quotient power root factor_value conversion);

sub product      { my ( $a, $b ) = @_; return Math::RiceMath::UnitsGlue::Algebra::product( $a, $b ); }
sub quotient     { my ( $a, $b ) = @_; return Math::RiceMath::UnitsGlue::Algebra::quotient( $a, $b ); }
sub power        { my ( $u, $k ) = @_; return Math::RiceMath::UnitsGlue::Algebra::power( $u, $k ); }
sub root         { my ( $u, $n ) = @_; return Math::RiceMath::UnitsGlue::Algebra::root( $u, $n ); }
sub factor_value { my ( $u, $type ) = @_; return Math::RiceMath::UnitsGlue::Algebra::factor_value( $u, $type ); }
sub conversion   { my ( $from, $to ) = @_; return Math::RiceMath::UnitsGlue::Algebra::conversion( $from, $to ); }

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

=head1 LICENSE

MIT OR Apache-2.0

=cut
