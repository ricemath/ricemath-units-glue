package Math::RiceMath::UnitsGlue::Error;

use strict;
use warnings;
use overload '""' => 'message', fallback => 1;

sub new {
    my ( $class, %fields ) = @_;
    ( $fields{kind} ) = $class =~ m/([^:]+)\z/xms;
    return bless \%fields, $class;
}
sub kind     { return $_[0]->{kind}; }
sub name     { return $_[0]->{name}; }
sub reason   { return $_[0]->{reason}; }
sub position { return $_[0]->{position}; }
sub from     { return $_[0]->{from}; }
sub to       { return $_[0]->{to}; }
sub throw    { die $_[0]; }

sub message {
    my ($self) = @_;
    my $kind = $self->kind;
    return "invalid input $self->{name}: $self->{reason}"            if $kind eq 'InvalidInput';
    return "syntax error at byte $self->{position}: $self->{reason}" if $kind eq 'Syntax';
    return "unknown unit at byte $self->{position}"                  if $kind eq 'UnknownUnit';
    return "the unit at byte $self->{position} takes no prefix"      if $kind eq 'PrefixNotAllowed';
    return
        "the affine unit at byte $self->{position} is in a compound expression (use delta_degC or delta_degF)"
        if $kind eq 'AffineInCompound';
    if ( $kind eq 'DimensionMismatch' ) {
        return
              'dimension mismatch: ['
            . join( ', ', @{ $self->{from}->{exponents} } )
            . '] and ['
            . join( ', ', @{ $self->{to}->{exponents} } ) . ']';
    }
    return "no value: $self->{reason}";
}

package Math::RiceMath::UnitsGlue::Error::InvalidInput;
our @ISA = qw(Math::RiceMath::UnitsGlue::Error);

package Math::RiceMath::UnitsGlue::Error::Syntax;
our @ISA = qw(Math::RiceMath::UnitsGlue::Error);

package Math::RiceMath::UnitsGlue::Error::UnknownUnit;
our @ISA = qw(Math::RiceMath::UnitsGlue::Error);

package Math::RiceMath::UnitsGlue::Error::PrefixNotAllowed;
our @ISA = qw(Math::RiceMath::UnitsGlue::Error);

package Math::RiceMath::UnitsGlue::Error::AffineInCompound;
our @ISA = qw(Math::RiceMath::UnitsGlue::Error);

package Math::RiceMath::UnitsGlue::Error::DimensionMismatch;
our @ISA = qw(Math::RiceMath::UnitsGlue::Error);

package Math::RiceMath::UnitsGlue::Error::NoValue;
our @ISA = qw(Math::RiceMath::UnitsGlue::Error);

1;
__END__
=head1 NAME

Math::RiceMath::UnitsGlue::Error - typed Rust-compatible errors

=head1 DESCRIPTION

Construct a variant with C<new(name =E<gt> ..., reason =E<gt> ...)>.
The subclasses InvalidInput, Syntax, UnknownUnit, PrefixNotAllowed,
AffineInCompound, DimensionMismatch and NoValue retain the Rust variant fields.
C<kind>, C<name>, C<reason>, C<position>, C<from> and C<to> read those fields.
C<message> and stringification give Rust Display text; C<throw> dies with the object.

=cut
