package Math::RiceMath::UnitsGlue;

use strict;
use warnings;

our $VERSION = 'v0.1.2';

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
use Math::RiceMath::UnitsGlue::Bulk
    qw(bulk_find bulk_shape call_batch call_batch_stats convert_table stats_merge summary_init summary_merge summary_count summary_failed summary_mean summary_std_dev summary_min summary_max);
our @EXPORT_OK = qw(Error Dimension Rational Unit Conversion UnitDef Prefix Argument Kind Role
    product quotient power root factor_value conversion
    convert convert_exact format_base symbol_of find_unit find_prefix
    parse_unit convert_text arguments find_argument check_argument
    bulk_find bulk_shape call_batch call_batch_stats convert_table stats_merge summary_init summary_merge summary_count summary_failed summary_mean summary_std_dev summary_min summary_max);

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

Version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::UnitsGlue qw(find_unit factor_value convert_text);

    my $foot = find_unit('ft');
    printf "foot factor: %.8g\n", factor_value($foot);
    printf "32 degF in degC: %.8g\n", convert_text(32, 'degF', 'degC');

=head1 DESCRIPTION

This library parses units, converts values, calculates unit algebra and checks units stated in function specs.
It is pure Perl with no non-core runtime dependencies. Exact arithmetic uses core L<Math::BigInt>.

=head1 INSTALLATION

Perl 5.20 or later is required. Install the published package with C<cpanm Math::RiceMath::UnitsGlue>.

=head1 EXPORTS

Nothing is exported by default. Import C<@EXPORT_OK> names with C<use Math::RiceMath::UnitsGlue qw(convert_text);>.

=head1 FUNCTIONS

Import names used in examples. Unit operands are Unit objects; exact values are Rational objects. C<$type> is C<'f64'>
(default) or C<'f32'>; both return Perl scalars. Shared limits are in L</NUMBER TYPES AND ACCURACY>. Error names refer
to L</ERRORS>. Type-name functions take no arguments, throw no errors and return class names.

=head2 product

C<product($a, $b)> multiplies linear units and returns a Unit. It throws C<InvalidInput> for affine units or C<NoValue>
for exceeded limits. Example: C<product(find_unit('ft'), find_unit('ft'));>.

=head2 quotient

C<quotient($a, $b)> divides linear units and returns a Unit. It throws C<InvalidInput> for affine units or C<NoValue>
for exceeded limits. Example: C<quotient(find_unit('m'), find_unit('s'));>.

=head2 power

C<power($u, $k)> returns a linear Unit raised to integer C<$k>. It throws C<InvalidInput> for affine units or C<NoValue>
for exceeded limits. Example: C<power(find_unit('ft'), 2);>.

=head2 root

C<root($u, $n)> returns an exact root Unit. The unit must be linear; integer C<$n> must be positive. Dimensions, factor
and pi power must have exact roots. It throws C<InvalidInput> for invalid or inexact roots, or C<NoValue> for exceeded
limits. Example: C<root(power(find_unit('ft'), 2), 2);>.

=head2 factor_value

C<factor_value($u, $type)> returns a finite normal floating Unit factor. Exceeded limits throw C<NoValue>. Example:
C<factor_value(find_unit('ft'), 'f32');>.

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

C<format_base($dimension, \$buffer)> returns SI base-unit text (C<1> for dimensionless input). It writes the buffer
prefix and preserves other bytes. Insufficient byte-string capacity throws C<InvalidInput>. Example: C<my $buf = "\0" x
64; format_base(Dimension-E<gt>FORCE, \$buf);>.

=head2 symbol_of

C<symbol_of($u)> returns the first table symbol matching all Unit fields. It throws C<InvalidInput> if no row matches.
Example: C<symbol_of(find_unit('ft'));>.

=head2 find_unit

C<find_unit($symbol)> returns a Unit for case-sensitive text. It tries exact symbols, C<da>, then single-character
prefixes. C<u> and the micro sign mean micro. Mass prefixes attach to C<g>. It throws C<UnknownUnit>,
C<PrefixNotAllowed> or C<NoValue>, at position zero. Example: C<find_unit('km');>.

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
A hash reference C<{ value =E<gt> 68, std_dev =E<gt> 1.8 }> in place of C<$value> gives a hash reference of the
same form; C<std_dev> is scaled by the absolute value of the ratio and no offset is added to it.
A C<std_dev> that is negative, infinite or NaN throws C<InvalidInput> (C<std_dev>). C<convert> takes the same form.

=head2 arguments

C<arguments($krate, $function, $variant)> returns an array reference of Argument rows. Names must match exactly. Only
source-spec units are included, currently psychro C<si> and C<ip>. Missing names throw C<InvalidInput>. No calculation
runs. Example: C<arguments('ricemath-psychro', 'calc_from_rel_hum', 'si');>.

=head2 find_argument

C<find_argument($krate, $function, $variant, $name)> returns the first Argument row with these exact names. Missing
names throw C<InvalidInput>. Example: C<my $arg = find_argument('ricemath-psychro', 'calc_from_rel_hum', 'si',
't_dry_bulb');>.

=head2 check_argument

C<check_argument($argument, $unit)> returns a Conversion from a caller Unit to an Argument's stated unit. It throws
C<DimensionMismatch> for unequal dimensions or C<NoValue> for unrepresentable conversions. Example:
C<check_argument($arg, find_unit('degF'));>.

=head2 bulk_find

Finds a bulk function id by its exact name.

C<bulk_find($name)>. The id 0, 1 or 2; -1 for an unknown name.

No exception; an unknown name returns -1.

Example: C<bulk_find('convert')>.

Looks up the three bulk table names.

=head2 bulk_shape

Gives the input and output counts of a bulk function.

C<bulk_shape($id)>. The input count plus 256 times the output count; -1 for an unknown id.

No exception; an unknown id returns -1.

Example: C<bulk_shape(0)>.

Reads the bulk table shape. Shapes are 259, 516 and 257.

=head2 call_batch

Runs one formula on columns of values.

C<call_batch($id, $inputs, $outputs, $status)>. Writes output columns and row statuses; returns no value. Failed rows have NaN results.

InvalidInput for a bad call, before anything is written. Row status: 0 success, 1 invalid input, 2 dimension mismatch, 3 no value, 4 unknown unit index, 5 other.

Example: C<call_batch(2, [[0,1]], [[0,0]], [0,0])>.

Calls the existing scalar functions in row order. Unit inputs are zero-based indices of Math::RiceMath::UnitsGlue::Lookup::units(). Input order is value/from/to, value/std_dev/from/to, or unit; output order is result, value/std_dev, or value.

=head2 call_batch_stats

Runs columns and records statistics of the results in the same pass.

C<call_batch_stats($id, $inputs, $outputs, $status, $options)>. Updates each requested statistics record and optional output arrays; returns no value. statistics is an array with one hash or undef per result column.

InvalidInput for a bad shape, histogram or group number, before anything is written.

Example: C<call_batch_stats(2, [[0,1]], undef, undef, {rows=E<gt>2, statistics=E<gt>[{summary=E<gt>summary_init()}]})>.

Runs the scalar functions and updates statistics in row order. A failed row counts in summary and group failed counts and contributes to no other statistic. Chunked calls retain equal bits when they reuse the records and advance first_row.

=head2 convert_table

Converts values with different source unit texts to one target unit.

C<convert_table($values, $from_units, $to_unit)>. A hash with values, errors, status, converted, failed, first_failed and dimension. Failed rows have NaN, an Error object and the C error kind. first_failed is undef when every row succeeds.

InvalidInput for a length mismatch; target parser errors before any row runs. A source or value error is recorded per row.

Example: C<convert_table([3], ['ft'], 'm')>.

Parses the target once and calls the existing converter for each source text. The dimension is a Dimension object.

=head2 summary_init

Makes an empty running summary.

C<summary_init()>. A new hash reference for counts, mean, sum of squares and extrema.

None.

Example: C<summary_init()>.

Initializes all counts and sums to zero and leaves extrema absent.

=head2 summary_merge

Adds one running summary to another.

C<summary_merge($into, $other)>. The destination hash, updated in place. The source stays unchanged unless it is also the destination.

None for valid summary records.

Example: C<summary_merge(summary_init(), summary_init())>.

Uses the pairwise count, mean and sum-of-squares update of the shared number crate. Counts and extrema agree with an ordered pass; final mean and deviation bits may differ. Extreme ties choose the smaller row number.

=head2 stats_merge

Adds matching sets of column statistics.

C<stats_merge($into, $other)>. The destination statistics hash, updated in place; source is unchanged.

InvalidInput if parts differ, before any part changes.

Example: C<stats_merge({summary=E<gt>summary_init()}, {summary=E<gt>summary_init()})>.

Merges summaries with summary_merge and adds limit and histogram counts. Group ids need not match; each group summary is merged by its group index.

=head2 summary_count

Reads the number of good rows of a summary.

C<summary_count($summary)>. A nonnegative integer.

None for a valid summary record.

Example: C<summary_count(summary_init())>.

Reads the stored count.

=head2 summary_failed

Reads the number of failed rows of a summary.

C<summary_failed($summary)>. A nonnegative integer.

None for a valid summary record.

Example: C<summary_failed(summary_init())>.

Reads the stored count.

=head2 summary_mean

Reads the arithmetic mean of a summary.

C<summary_mean($summary)>. A number, or undef when there are no good rows.

None for a valid summary record.

Example: C<summary_mean(summary_init())>.

Reads the running mean.

=head2 summary_std_dev

Reads the sample standard deviation of a summary.

C<summary_std_dev($summary)>. A number, or undef when fewer than two good rows exist.

None for a valid summary record.

Example: C<summary_std_dev(summary_init())>.

Takes the square root of the sum of squared deviations divided by count minus one.

=head2 summary_min

Reads the smallest result and its global row of a summary.

C<summary_min($summary)>. A new array reference [row, value], or undef when there are no good rows. Changing that array does not change the summary.

None for a valid summary record.

Example: C<summary_min(summary_init())>.

Reads the stored extreme. In an ordered pass the first row wins a tie; a merge chooses the smaller row number.

=head2 summary_max

Reads the largest result and its global row of a summary.

C<summary_max($summary)>. A new array reference [row, value], or undef when there are no good rows. Changing that array does not change the summary.

None for a valid summary record.

Example: C<summary_max(summary_init())>.

Reads the stored extreme. In an ordered pass the first row wins a tie; a merge chooses the smaller row number.

=head2 Error

C<Error()> returns C<Math::RiceMath::UnitsGlue::Error>. Example: C<Error();>.

=head2 Dimension

C<Dimension()> returns C<Math::RiceMath::UnitsGlue::Dimension>. Example: C<Dimension();>.

=head2 Rational

C<Rational()> returns C<Math::RiceMath::UnitsGlue::Rational>. Example: C<Rational();>.

=head2 Unit

C<Unit()> returns C<Math::RiceMath::UnitsGlue::Unit>. Example: C<Unit();>.

=head2 Conversion

C<Conversion()> returns C<Math::RiceMath::UnitsGlue::Conversion>. Example: C<Conversion();>.

=head2 UnitDef

C<UnitDef()> returns C<Math::RiceMath::UnitsGlue::UnitDef>. Example: C<UnitDef();>.

=head2 Prefix

C<Prefix()> returns C<Math::RiceMath::UnitsGlue::Prefix>. Example: C<Prefix();>.

=head2 Argument

C<Argument()> returns C<Math::RiceMath::UnitsGlue::Argument>. Example: C<Argument();>.

=head2 Kind

C<Kind()> returns C<Math::RiceMath::UnitsGlue::Kind>. Example: C<Kind();>.

=head2 Role

C<Role()> returns C<Math::RiceMath::UnitsGlue::Role>. Example: C<Role();>.

=head1 ERRORS

Errors derive from C<Math::RiceMath::UnitsGlue::Error>. Subclasses and their fields are:

    InvalidInput       name, reason   Invalid values, affine algebra, inexact roots,
                                     missing signatures, short buffers, unmatched symbols.
    Syntax             position, reason   Invalid expressions, exponents or nesting.
    UnknownUnit        position       Unknown unit symbol or prefix.
    PrefixNotAllowed   position       Prefix on a unit that refuses it.
    AffineInCompound   position       Absolute temperature in a compound expression.
    DimensionMismatch  from, to       Incompatible Dimension objects.
    NoValue            reason         Integer overflow, pi limit or unrepresentable result.

C<new(%fields)> constructs an error; C<throw> throws it; C<kind> returns the subclass suffix. C<message> stringifies it.
Field methods are C<name>, C<reason>, C<position>, C<from>, C<to>; absent fields return C<undef>.
Catch with C<eval>; save C<$@>, then check C<blessed> and C<isa>.
Positions are zero-based UTF-8 byte offsets. Unknown Kind or Role names and table I/O throw plain exceptions.

=head1 NUMBER TYPES AND ACCURACY

Pass large exact integers as strings to avoid prior rounding. Rational integer magnitudes are at most C<2**127 - 1>.
Dimensions check i32 intermediate results in kg, m, s, A, K, mol, cd order. Unit pi powers are at most four in
magnitude; conversion pi powers are at most eight. SI mapping: C<(v + offset) * factor * pi**pi>.
Conversion: C<(value - zero) * ratio * pi**pi>. Rational C<to_f64> and C<to_f32> round to nearest, ties to even;
outside the supported range they return C<undef>. Factors round the rational, pi power, then their product.
Conversions subtract the rounded zero point first. Results are exactly zero there. C<f32> rounds to single precision.
Inputs must be finite. Nonzero conversion coefficients must be normal in the selected precision.
Operations follow the Rust order. Floating results have rounding error. Replay tests check generated tolerances.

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

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0. See LICENSE and L<https://justanyone.com>.

=cut
