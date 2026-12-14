package Math::RiceMath::UnitsGlue;

use strict;
use warnings;

our $VERSION = 'v0.1.1';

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

sub parse_unit     { my @args = @_; return $PRS->can('parse_unit')->(@args); }
sub convert_text   { my @args = @_; return $PRS->can('convert_text')->(@args); }
sub arguments      { my @args = @_; return $SIG->can('arguments')->(@args); }
sub find_argument  { my @args = @_; return $SIG->can('find_argument')->(@args); }
sub check_argument { my @args = @_; return $SIG->can('check_argument')->(@args); }

sub convert       { my @args = @_; return $CNV->can('convert')->(@args); }
sub convert_exact { my @args = @_; return $CNV->can('convert_exact')->(@args); }
sub format_base   { my @args = @_; return $FMT->can('format_base')->(@args); }
sub symbol_of     { my @args = @_; return $FMT->can('symbol_of')->(@args); }
sub find_unit     { my @args = @_; return $LKP->can('find_unit')->(@args); }
sub find_prefix   { my @args = @_; return $LKP->can('find_prefix')->(@args); }

sub product      { my @args = @_; return $ALG->can('product')->(@args); }
sub quotient     { my @args = @_; return $ALG->can('quotient')->(@args); }
sub power        { my @args = @_; return $ALG->can('power')->(@args); }
sub root         { my @args = @_; return $ALG->can('root')->(@args); }
sub factor_value { my @args = @_; return $ALG->can('factor_value')->(@args); }
sub conversion   { my @args = @_; return $ALG->can('conversion')->(@args); }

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

Math::RiceMath::UnitsGlue - parse units and convert values with exact unit factors

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::UnitsGlue qw(find_unit factor_value convert_text);

    my $foot = find_unit('ft');
    printf "foot factor: %.8g\n", factor_value($foot);
    printf "32 degF in degC: %.8g\n", convert_text(32, 'degF', 'degC');

This prints C<foot factor: 0.3048> and C<32 degF in degC: 0> on separate lines.

=head1 DESCRIPTION

This library parses unit expressions and converts values between units. It calculates products, quotients, powers and
exact roots of units. It also checks caller units against units stated in function specifications. It is pure Perl with
no non-core runtime dependencies. It needs no compiler, shared library, XS extension or FFI. Exact arithmetic uses core
L<Math::BigInt>.

=head1 INSTALLATION

Perl 5.20 or later is required. To install the published package, run:

    cpanm Math::RiceMath::UnitsGlue

The distribution tests need L<Test2::V0>.

=head1 EXPORTS

Nothing is exported by default. Use C<@EXPORT_OK> names to import functions:

    use Math::RiceMath::UnitsGlue qw(convert_text Rational);

Every optional export has an entry below. The type-name functions take no arguments and return fully qualified class
names. For example, C<Rational-E<gt>new(3, 2)> constructs a fraction after importing C<Rational>.

=head1 FUNCTIONS

Import the functions used in each example. Unit operands are Unit objects. Exact values are Rational objects. The
optional C<$type> is C<'f64'> (default) or C<'f32'>; both return Perl scalars. See L</NUMBER TYPES AND ACCURACY> for
shared limits. Error names refer to L</ERRORS> subclasses. The ten type-name functions take no arguments and throw no
errors. They return fully qualified class names.

=head2 product

C<product($a, $b)> multiplies linear units and returns a Unit. Both offsets must be zero. It throws C<InvalidInput> for
affine units or C<NoValue> for exceeded limits. Example: C<product(find_unit('ft'), find_unit('ft'));>.

=head2 quotient

C<quotient($a, $b)> divides linear units and returns a Unit. Both offsets must be zero. It throws C<InvalidInput> for
affine units or C<NoValue> for exceeded limits. Example: C<quotient(find_unit('m'), find_unit('s'));>.

=head2 power

C<power($u, $k)> returns a linear Unit raised to integer C<$k>. It throws C<InvalidInput> for affine units or C<NoValue>
for exceeded limits. Example: C<power(find_unit('ft'), 2);>.

=head2 root

C<root($u, $n)> returns an exact root Unit. The unit must be linear; integer C<$n> must be positive. Dimensions, factor
and pi power must have exact roots. It throws C<InvalidInput> for invalid or inexact roots, or C<NoValue> for exceeded
limits. Example: C<root(power(find_unit('ft'), 2), 2);>.

=head2 factor_value

C<factor_value($u, $type)> returns a floating Unit factor. It must be finite and normal in the selected precision. It
throws C<NoValue> for exceeded limits. Example: C<factor_value(find_unit('ft'), 'f32');>.

=head2 conversion

C<conversion($from, $to)> returns a Conversion with exact C<ratio>, integer C<pi> and exact source C<zero>. Absolute
temperatures are permitted. It throws C<DimensionMismatch> for unequal dimensions or C<NoValue> for overflow or an
irrational zero point. Example: C<conversion(find_unit('degF'), find_unit('degC'));>.

=head2 convert

C<convert($value, $from, $to, $type)> returns a converted number. It throws C<InvalidInput> for nonfinite input,
C<DimensionMismatch> for unequal dimensions, or C<NoValue> for unrepresentable coefficients, zero points or results.
Example: C<convert(32, find_unit('degF'), find_unit('degC'), 'f32');>.

=head2 convert_exact

C<convert_exact($value, $from, $to)> converts a Rational to a Rational. It throws C<DimensionMismatch> for unequal
dimensions or C<NoValue> for nonzero conversion pi powers or integer overflow. Example:
C<convert_exact(Rational-E<gt>from_int(3), find_unit('ft'), find_unit('m'));>.

=head2 format_base

C<format_base($dimension, \$buffer)> returns SI base-unit text and writes the buffer prefix. It preserves remaining
bytes. A dimensionless input gives C<1>. The buffer is a scalar byte string; insufficient capacity throws
C<InvalidInput>. Example: C<my $buf = "\0" x 64; format_base(Dimension-E<gt>FORCE, \$buf);>.

=head2 symbol_of

C<symbol_of($u)> returns the first table symbol matching all Unit fields. It throws C<InvalidInput> if no row matches.
Example: C<symbol_of(find_unit('ft'));>.

=head2 find_unit

C<find_unit($symbol)> returns a Unit. Symbols are case sensitive. Lookup tries exact symbols, C<da>, then
single-character prefixes. Both C<u> and the micro sign mean micro. Mass prefixes attach to C<g>. It throws
C<UnknownUnit>, C<PrefixNotAllowed> or C<NoValue>. Lookup positions are zero. Example: C<find_unit('km');>.

=head2 find_prefix

C<find_prefix($symbol)> returns a Prefix row for case-sensitive text. Its fields are C<symbol>, C<name>, C<exponent>. It
throws C<UnknownUnit> at position zero for absent prefixes. Example: C<find_prefix('k');>.

=head2 parse_unit

C<parse_unit($text)> returns a Unit. Use explicit C<*>, C</>, C<^>, signed integer powers, parentheses and C<1>. ASCII
spaces may surround tokens. Products and quotients associate left to right. Exponent magnitude is at most 99; nesting is
at most eight. Symbols use ASCII letters, underscores and the micro sign. Use C<degC> and C<degF> alone; use
C<delta_degC> and C<delta_degF> in compounds. C<K> and C<degR> are linear. It throws C<Syntax>, C<UnknownUnit>,
C<PrefixNotAllowed>, C<AffineInCompound> or C<NoValue>. Example: C<parse_unit('kg*m/s^2');>.

=head2 convert_text

C<convert_text($value, $from_text, $to_text, $type)> parses expressions and returns a converted number. Inputs follow
C<parse_unit> and C<convert> rules. It can throw all their errors, including C<InvalidInput> for nonfinite values.
Example: C<convert_text(32, 'degF', 'degC', 'f32');>.

=head2 arguments

C<arguments($krate, $function, $variant)> returns an array reference of Argument rows. Names must match the table
exactly. Only units stated in source specs are included, currently psychro C<si> and C<ip>. It throws C<InvalidInput>
for missing names. It does not run calculations. Example: C<arguments('ricemath-psychro', 'calc_from_rel_hum', 'si');>.

=head2 find_argument

C<find_argument($krate, $function, $variant, $name)> returns the first Argument row with these exact names. Missing
names throw C<InvalidInput>. Example: C<my $arg = find_argument('ricemath-psychro', 'calc_from_rel_hum', 'si',
't_dry_bulb');>.

=head2 check_argument

C<check_argument($argument, $unit)> returns a Conversion from a caller Unit to an Argument's stated unit. It throws
C<DimensionMismatch> for unequal dimensions or C<NoValue> for unrepresentable conversions. Example:
C<check_argument($arg, find_unit('degF'));>.

=head2 Error

C<Error()> returns C<Math::RiceMath::UnitsGlue::Error>. Example: C<my $class = Error();>. See
L<Math::RiceMath::UnitsGlue::Error> for methods.

=head2 Dimension

C<Dimension()> returns C<Math::RiceMath::UnitsGlue::Dimension>. Example: C<my $class = Dimension();>. See
L<Math::RiceMath::UnitsGlue::Dimension> for methods.

=head2 Rational

C<Rational()> returns C<Math::RiceMath::UnitsGlue::Rational>. Example: C<my $class = Rational();>. See
L<Math::RiceMath::UnitsGlue::Rational> for methods.

=head2 Unit

C<Unit()> returns C<Math::RiceMath::UnitsGlue::Unit>. Example: C<my $class = Unit();>. See
L<Math::RiceMath::UnitsGlue::Unit> for methods.

=head2 Conversion

C<Conversion()> returns C<Math::RiceMath::UnitsGlue::Conversion>. Example: C<my $class = Conversion();>. See
L<Math::RiceMath::UnitsGlue::Unit> for methods.

=head2 UnitDef

C<UnitDef()> returns C<Math::RiceMath::UnitsGlue::UnitDef>. Example: C<my $class = UnitDef();>. See
L<Math::RiceMath::UnitsGlue::Table> for methods.

=head2 Prefix

C<Prefix()> returns C<Math::RiceMath::UnitsGlue::Prefix>. Example: C<my $class = Prefix();>. See
L<Math::RiceMath::UnitsGlue::Table> for methods.

=head2 Argument

C<Argument()> returns C<Math::RiceMath::UnitsGlue::Argument>. Example: C<my $class = Argument();>. See
L<Math::RiceMath::UnitsGlue::Table> for methods.

=head2 Kind

C<Kind()> returns C<Math::RiceMath::UnitsGlue::Kind>. Example: C<my $class = Kind();>. See
L<Math::RiceMath::UnitsGlue::Table> for methods.

=head2 Role

C<Role()> returns C<Math::RiceMath::UnitsGlue::Role>. Example: C<my $class = Role();>. See
L<Math::RiceMath::UnitsGlue::Table> for methods.

=head1 ERRORS

Operations throw objects derived from C<Math::RiceMath::UnitsGlue::Error>. Subclasses below use this namespace. Catch
them with C<eval>. Save C<$@> immediately. Use C<blessed> and C<isa> to check the object before reading fields.
Stringification calls C<message>. Absent fields return C<undef>. C<kind> returns the subclass suffix. C<new(%fields)>
constructs an error. C<throw> throws that object. Methods C<name>, C<reason>, C<position>, C<from> and C<to> read
fields.

C<InvalidInput>: C<name>, C<reason>. Invalid values, affine algebra, inexact roots, missing signatures, short buffers or
unmatched table symbols.

C<Syntax>: C<position>, C<reason>. Invalid expressions, excessive exponents or excessive nesting.

C<UnknownUnit>: C<position>. Unknown unit symbols or prefixes.

C<PrefixNotAllowed>: C<position>. A prefix on a unit that refuses prefixes.

C<AffineInCompound>: C<position>. An absolute temperature inside a compound expression.

C<DimensionMismatch>: C<from>, C<to>, both Dimension objects. Incompatible dimensions.

C<NoValue>: C<reason>. Integer overflow, a pi limit or an unrepresentable result.

Parser positions are zero-based UTF-8 byte offsets, not character indices. Kind and Role constructors use plain string
exceptions for unknown names. Table-file I/O failures also use ordinary Perl exceptions.

=head1 NUMBER TYPES AND ACCURACY

Pass large exact integers as strings to avoid rounding by Perl before the call. Rational numerators and denominators
have magnitude at most C<2**127 - 1>. Math::BigInt does not remove these limits. Dimension operations check i32
intermediate results. Unit pi powers have magnitude at most four. Conversion pi powers have magnitude at most eight.

A unit maps C<v> to SI as C<(v + offset) * factor * pi**pi>. A Conversion maps a source value as C<(value - zero) *
ratio * pi**pi>. Rational C<to_f64> and C<to_f32> round to nearest, with ties to even. They return C<undef> outside the
supported range. Floating factors round the rational and the pi power, then their product. Conversions subtract the
rounded zero point before multiplication. The result is exactly zero at that rounded zero point.

The default precision is C<f64>. Use C<f32> for explicit single-precision rounding. Both return Perl scalars. Inputs
must be finite. Nonzero conversion coefficients must be normal in the selected precision. The operations follow the Rust
method and operation order. Exact results retain integer limits. Floating results have rounding error. The bundled
replay tests check generated exact values and float tolerances.

=head1 SEE ALSO

L<Math::RiceMath>, L<Math::RiceMath::UnitsGlue::Error>, L<Math::RiceMath::UnitsGlue::Dimension>,
L<Math::RiceMath::UnitsGlue::Rational>, L<Math::RiceMath::UnitsGlue::Unit>, L<Math::RiceMath::UnitsGlue::Table>,
L<Math::RiceMath::UnitsGlue::Algebra>, L<Math::RiceMath::UnitsGlue::Convert>, L<Math::RiceMath::UnitsGlue::Lookup>,
L<Math::RiceMath::UnitsGlue::Format>, L<Math::RiceMath::UnitsGlue::Parse>, L<Math::RiceMath::UnitsGlue::Signature>.

L<Perl guide|https://github.com/ricemath/ricemath-units-glue/blob/HEAD/docs/perl.md> and
L<RiceMath|https://ricemath.com/>.

=head1 SUPPORT

Report issues at L<https://github.com/ricemath/ricemath-units-glue/issues>. See
L<https://metacpan.org/pod/Math::RiceMath::UnitsGlue> for the package page.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.

Licensed under MIT OR Apache-2.0. See the distribution's LICENSE file.

L<https://justanyone.com>

=cut
