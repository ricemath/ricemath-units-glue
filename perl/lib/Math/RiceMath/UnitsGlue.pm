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

This library parses unit expressions and converts values between units. It calculates products, quotients,
powers and exact roots of units. It also checks caller units against units stated in function specifications.
It is pure Perl with no non-core runtime dependencies. It needs no compiler, shared library, XS extension or
FFI. Exact arithmetic uses core L<Math::BigInt>.

=head1 INSTALLATION

Perl 5.20 or later is required. To install the published package, run:

    cpanm Math::RiceMath::UnitsGlue

The distribution tests need L<Test2::V0>.

=head1 EXPORTS

Nothing is exported by default. Use C<@EXPORT_OK> names to import functions:

    use Math::RiceMath::UnitsGlue qw(convert_text Rational);

Every optional export has an entry below. The type-name functions take no arguments and return fully qualified
class names. For example, C<Rational-E<gt>new(3, 2)> constructs a fraction after importing C<Rational>.

=head1 FUNCTIONS

Examples below assume that the named functions are imported. Unit operands must be Unit objects. Exact values
must be Rational objects. The optional C<$type> is C<'f64'> by default or C<'f32'>. Both float types return
Perl scalars. See L</NUMBER TYPES AND ACCURACY> for the shared integer, pi and float limits. Errors below are
subclasses of C<Math::RiceMath::UnitsGlue::Error>. Table-file I/O can also throw ordinary Perl exceptions.

=head2 product

C<product($a, $b)> multiplies two linear units. It returns a Unit. Both operands must have zero offsets. It
throws C<InvalidInput> for an affine operand. It throws C<NoValue> if an exponent, factor or pi power exceeds
its limit. Example: C<my $area = product(find_unit('ft'), find_unit('ft'));>.

=head2 quotient

C<quotient($a, $b)> divides one linear unit by another. It returns a Unit. Both offsets must be zero. It
throws C<InvalidInput> for an affine operand. It throws C<NoValue> if an exponent, factor or pi power exceeds
its limit. Example: C<my $speed = quotient(find_unit('m'), find_unit('s'));>.

=head2 power

C<power($u, $k)> raises a linear unit to an integer power C<$k>. It returns a Unit. Checked dimension results
must fit i32. It throws C<InvalidInput> for an affine unit. It throws C<NoValue> for an exponent, factor or pi
power outside its limit. Example: C<my $area = power(find_unit('ft'), 2);>.

=head2 root

C<root($u, $n)> returns the exact C<$n>-th root as a Unit. C<$u> must be linear. C<$n> must be an integer of
at least one. The factor numerator, denominator, dimension and pi power must have exact roots. It throws
C<InvalidInput> for an affine unit, an invalid degree or an inexact root. It can throw C<NoValue> for an
unrepresentable result. Example: C<my $length = root(power(find_unit('ft'), 2), 2);>.

=head2 factor_value

C<factor_value($u, $type)> returns the floating factor of a Unit. The optional type selects f64 or f32
rounding. The factor must be finite and normal in that precision. Unit pi powers have magnitude at most four.
It throws C<NoValue> when these limits cannot be met. Example: C<my $factor = factor_value(find_unit('ft'),
'f32');>.

=head2 conversion

C<conversion($from, $to)> returns a Conversion between equal dimensions. Absolute temperature units are
permitted. Its fields are the exact C<ratio>, integer C<pi> power and exact source C<zero> point. It throws
C<DimensionMismatch> for different dimensions. It throws C<NoValue> for integer overflow or a zero point that
is not rational. Example: C<my $c = conversion(find_unit('degF'), find_unit('degC'));>.

=head2 convert

C<convert($value, $from, $to, $type)> converts a finite number. It returns a Perl scalar in the selected
precision. Units must have equal dimensions. Nonzero coefficients must be normal in that precision. It throws
C<InvalidInput> for a nonfinite value, C<DimensionMismatch> for incompatible units, or C<NoValue> for an
unrepresentable coefficient, zero point or result. Example: C<my $celsius = convert(32, find_unit('degF'),
find_unit('degC'), 'f32');>.

=head2 convert_exact

C<convert_exact($value, $from, $to)> converts a Rational and returns a Rational. Units must have equal
dimensions. The conversion pi power must be zero. It throws C<DimensionMismatch> for incompatible units or
C<NoValue> for a nonzero pi power or integer overflow. Example: C<my $metres =
convert_exact(Rational-E<gt>from_int(3), find_unit('ft'), find_unit('m')); print $metres-E<gt>to_string; #
1143/1250>.

=head2 format_base

C<format_base($dimension, \$buffer)> returns SI base-unit text. The Dimension has seven exponents in kg, m, s,
A, K, mol, cd order. The buffer must be a scalar byte string with enough capacity. The function writes the
text prefix and preserves the remaining bytes. A dimensionless input returns C<1>. It throws C<InvalidInput>
if the buffer is too short. Example: C<my $buffer = "\0" x 64; my $text =
format_base(parse_unit('kg*m/s^2')-E<gt>dimension, \$buffer);>.

=head2 symbol_of

C<symbol_of($u)> returns the first matching table symbol as text. The Unit must equal a table row in all
stored fields. It throws C<InvalidInput> if no table unit is equal. Example: C<my $symbol =
symbol_of(find_unit('ft'));>.

=head2 find_unit

C<find_unit($symbol)> returns a Unit for case-sensitive symbol text. It tries an exact symbol first, then
C<da>, then one-character prefixes. Both C<u> and the micro sign denote micro. Mass prefixes attach to C<g>.
It throws C<UnknownUnit> for an unknown symbol, C<PrefixNotAllowed> for a unit that refuses a prefix, or
C<NoValue> for an unrepresentable factor. Lookup error positions are zero. Example: C<my $foot =
find_unit('ft');>.

=head2 find_prefix

C<find_prefix($symbol)> returns a Prefix row for case-sensitive prefix text. Its accessors are C<symbol>,
C<name> and C<exponent>. It throws C<UnknownUnit> at position zero if the prefix is absent. Example: C<my
$kilo = find_prefix('k');>.

=head2 parse_unit

C<parse_unit($text)> returns a Unit from a unit expression. Use explicit C<*>, C</>, C<^>, signed integer
powers, parentheses and C<1>. ASCII spaces are permitted around tokens. Products and quotients associate from
left to right. Exponent magnitude is at most 99. Nesting is at most eight. Symbols use ASCII letters,
underscores and the micro sign. Use C<degC> and C<degF> alone. Use C<delta_degC> and C<delta_degF> in
compounds. C<K> and C<degR> are linear. It throws C<Syntax>, C<UnknownUnit>, C<PrefixNotAllowed>,
C<AffineInCompound> or C<NoValue>. Positions are UTF-8 byte offsets. Example: C<my $force =
parse_unit('kg*m/s^2');>.

=head2 convert_text

C<convert_text($value, $from_text, $to_text, $type)> parses two unit expressions and returns a converted
number. The value must be finite. The text follows C<parse_unit> rules. Precision follows C<convert> rules. It
throws C<InvalidInput> for a nonfinite value. It can throw all the errors of C<parse_unit> and C<convert>.
Example: C<my $celsius = convert_text(32, 'degF', 'degC', 'f32');>.

=head2 arguments

C<arguments($krate, $function, $variant)> returns an array reference of Argument rows. All three names must
match the signature table exactly. The table contains only units stated in source specs, currently psychro
C<si> and C<ip> rows. This function does not run the named calculation. It throws C<InvalidInput> for an
absent crate, function or variant. Example: C<my $rows = arguments('ricemath-psychro', 'calc_from_rel_hum',
'si');>.

=head2 find_argument

C<find_argument($krate, $function, $variant, $name)> returns the first Argument row with these exact names. It
throws C<InvalidInput> for any missing name. It does not run the named function. Example: C<my $arg =
find_argument('ricemath-psychro', 'calc_from_rel_hum', 'si', 't_dry_bulb');>.

=head2 check_argument

C<check_argument($argument, $unit)> returns a Conversion from the caller's Unit to the stated unit of an
Argument row. It throws C<DimensionMismatch> for incompatible dimensions or C<NoValue> when the exact
conversion cannot be represented. It does not run the calculation. Example: C<my $arg =
find_argument('ricemath-psychro', 'calc_from_rel_hum', 'si', 't_dry_bulb'); my $c = check_argument($arg,
find_unit('degF'));>.

=head2 Error

C<Error()> returns the class name C<Math::RiceMath::UnitsGlue::Error>. It takes no arguments and throws no
errors. Example: C<my $class = Error();>. See L<Math::RiceMath::UnitsGlue::Error> for constructors and
methods.

=head2 Dimension

C<Dimension()> returns the class name C<Math::RiceMath::UnitsGlue::Dimension>. It takes no arguments and
throws no errors. Example: C<my $class = Dimension();>. See L<Math::RiceMath::UnitsGlue::Dimension> for
constructors and methods.

=head2 Rational

C<Rational()> returns the class name C<Math::RiceMath::UnitsGlue::Rational>. It takes no arguments and throws
no errors. Example: C<my $class = Rational();>. See L<Math::RiceMath::UnitsGlue::Rational> for constructors
and methods.

=head2 Unit

C<Unit()> returns the class name C<Math::RiceMath::UnitsGlue::Unit>. It takes no arguments and throws no
errors. Example: C<my $class = Unit();>. See L<Math::RiceMath::UnitsGlue::Unit> for constructors and methods.

=head2 Conversion

C<Conversion()> returns the class name C<Math::RiceMath::UnitsGlue::Conversion>. It takes no arguments and
throws no errors. Example: C<my $class = Conversion();>. See L<Math::RiceMath::UnitsGlue::Unit> for
constructors and methods.

=head2 UnitDef

C<UnitDef()> returns the class name C<Math::RiceMath::UnitsGlue::UnitDef>. It takes no arguments and throws no
errors. Example: C<my $class = UnitDef();>. See L<Math::RiceMath::UnitsGlue::Table> for constructors and
methods.

=head2 Prefix

C<Prefix()> returns the class name C<Math::RiceMath::UnitsGlue::Prefix>. It takes no arguments and throws no
errors. Example: C<my $class = Prefix();>. See L<Math::RiceMath::UnitsGlue::Table> for constructors and
methods.

=head2 Argument

C<Argument()> returns the class name C<Math::RiceMath::UnitsGlue::Argument>. It takes no arguments and throws
no errors. Example: C<my $class = Argument();>. See L<Math::RiceMath::UnitsGlue::Table> for constructors and
methods.

=head2 Kind

C<Kind()> returns the class name C<Math::RiceMath::UnitsGlue::Kind>. It takes no arguments and throws no
errors. Example: C<my $class = Kind();>. See L<Math::RiceMath::UnitsGlue::Table> for constructors and methods.

=head2 Role

C<Role()> returns the class name C<Math::RiceMath::UnitsGlue::Role>. It takes no arguments and throws no
errors. Example: C<my $class = Role();>. See L<Math::RiceMath::UnitsGlue::Table> for constructors and methods.

=head1 ERRORS

Operations throw objects derived from C<Math::RiceMath::UnitsGlue::Error>. Catch them with C<eval>. Save C<$@>
immediately. Use C<blessed> and C<isa> to check the object before reading fields. Stringification calls
C<message>. Absent fields return C<undef>. C<kind> returns the subclass suffix. C<new(%fields)> constructs an
error. C<throw> throws that object. Methods C<name>, C<reason>, C<position>, C<from> and C<to> read fields.

C<Math::RiceMath::UnitsGlue::Error::InvalidInput>: Fields: C<name>, C<reason>. Invalid values, affine algebra,
inexact roots, missing signatures, short buffers or unmatched table symbols.

C<Math::RiceMath::UnitsGlue::Error::Syntax>: Fields: C<position>, C<reason>. Invalid expressions, excessive
exponents or excessive nesting.

C<Math::RiceMath::UnitsGlue::Error::UnknownUnit>: Field: C<position>. Unknown unit symbols or prefixes.

C<Math::RiceMath::UnitsGlue::Error::PrefixNotAllowed>: Field: C<position>. A prefix on a unit that refuses
prefixes.

C<Math::RiceMath::UnitsGlue::Error::AffineInCompound>: Field: C<position>. An absolute temperature inside a
compound expression.

C<Math::RiceMath::UnitsGlue::Error::DimensionMismatch>: Fields: C<from>, C<to>, both Dimension objects.
Incompatible dimensions.

C<Math::RiceMath::UnitsGlue::Error::NoValue>: Field: C<reason>. Integer overflow, a pi limit or an
unrepresentable result.

Parser positions are zero-based UTF-8 byte offsets, not character indices. Kind and Role constructors use
plain string exceptions for unknown names. Table-file I/O failures also use ordinary Perl exceptions.

=head1 NUMBER TYPES AND ACCURACY

Pass large exact integers as strings to avoid rounding by Perl before the call. Rational numerators and
denominators have magnitude at most C<2**127 - 1>. Math::BigInt does not remove these limits. Dimension
operations check i32 intermediate results. Unit pi powers have magnitude at most four. Conversion pi powers
have magnitude at most eight.

A unit maps C<v> to SI as C<(v + offset) * factor * pi**pi>. A Conversion maps a source value as C<(value -
zero) * ratio * pi**pi>. Rational C<to_f64> and C<to_f32> round to nearest, with ties to even. They return
C<undef> outside the supported range. Floating factors round the rational and the pi power, then their
product. Conversions subtract the rounded zero point before multiplication. The result is exactly zero at that
rounded zero point.

The default precision is C<f64>. Use C<f32> for explicit single-precision rounding. Both return Perl scalars.
Inputs must be finite. Nonzero conversion coefficients must be normal in the selected precision. The
operations follow the Rust method and operation order. Exact results retain integer limits. Floating results
have rounding error. The bundled replay tests check generated exact values and float tolerances.

=head1 SEE ALSO

L<Math::RiceMath>, L<Math::RiceMath::UnitsGlue::Error>, L<Math::RiceMath::UnitsGlue::Dimension>,
L<Math::RiceMath::UnitsGlue::Rational>, L<Math::RiceMath::UnitsGlue::Unit>,
L<Math::RiceMath::UnitsGlue::Table>, L<Math::RiceMath::UnitsGlue::Algebra>,
L<Math::RiceMath::UnitsGlue::Convert>, L<Math::RiceMath::UnitsGlue::Lookup>,
L<Math::RiceMath::UnitsGlue::Format>, L<Math::RiceMath::UnitsGlue::Parse>,
L<Math::RiceMath::UnitsGlue::Signature>.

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
