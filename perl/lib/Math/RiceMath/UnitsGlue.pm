package Math::RiceMath::UnitsGlue;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
use Math::RiceMath::UnitsGlue::Error;
use Math::RiceMath::UnitsGlue::Dimension;
our @EXPORT_OK = qw(Error Dimension);

sub Error ()     { return 'Math::RiceMath::UnitsGlue::Error'; }
sub Dimension () { return 'Math::RiceMath::UnitsGlue::Dimension'; }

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

=head1 LICENSE

MIT OR Apache-2.0

=cut
