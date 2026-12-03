package Math::RiceMath::UnitsGlue;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::UnitsGlue - pure-Perl port of the ricemath units glue functions

=head1 SYNOPSIS

    use Math::RiceMath::UnitsGlue ();
    print $Math::RiceMath::UnitsGlue::VERSION, "\n";

=head1 DESCRIPTION

This dist is a pure-Perl port of the public functions of the units glue
crate. It needs no compiler and no module outside the Perl core. Later
releases add the functions to C<@EXPORT_OK>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
