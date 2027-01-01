package Math::RiceMath::UnitsGlue::Bulk;

use strict;
use warnings;
use Exporter 'import';
use Carp         qw(croak);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::UnitsGlue::Error;
use Math::RiceMath::UnitsGlue::Lookup;
use Math::RiceMath::UnitsGlue::Convert;
use Math::RiceMath::UnitsGlue::Algebra;
use Math::RiceMath::UnitsGlue::Parse;

our @EXPORT_OK = qw(bulk_find bulk_shape call_batch call_batch_stats convert_table
    stats_merge summary_init summary_merge summary_count summary_failed summary_mean
    summary_std_dev summary_min summary_max);
my @NAMES   = qw(convert convert_u factor_value);
my @INPUTS  = ( 3, 4, 1 );
my @OUTPUTS = ( 1, 2, 1 );
my $INF     = 9**9**9;
my $NAN     = $INF - $INF;
my $ERR     = 'Math::RiceMath::UnitsGlue::Error';

sub _finite {
    my ($x) = @_;
    return defined $x && looks_like_number($x) && $x == $x && abs($x) < $INF;
}

sub _invalid {
    my ( $name, $reason ) = @_;
    return "${ERR}::InvalidInput"->new( name => $name, reason => $reason )->throw;
}

sub bulk_find {
    my ($name) = @_;
    return -1 if !defined $name;
    for my $id ( 0 .. $#NAMES ) { return $id if $name eq $NAMES[$id]; }
    return -1;
}

sub bulk_shape {
    my ($id) = @_;
    return -1 if !_finite($id) || $id != int($id) || $id < 0 || $id > $#NAMES;
    return $INPUTS[$id] + 256 * $OUTPUTS[$id];
}

sub summary_init {
    return { count => 0, failed => 0, mean => 0, m2 => 0, min => undef, max => undef };
}
sub summary_count  { my ($s) = @_; return $s->{count}; }
sub summary_failed { my ($s) = @_; return $s->{failed}; }
sub summary_mean   { my ($s) = @_; return $s->{count} ? $s->{mean} : undef; }

sub summary_std_dev {
    my ($s) = @_;
    return $s->{count} < 2 ? undef : sqrt( $s->{m2} / ( $s->{count} - 1 ) );
}
sub summary_min { my ($s) = @_; return defined $s->{min} ? [ @{ $s->{min} } ] : undef; }
sub summary_max { my ($s) = @_; return defined $s->{max} ? [ @{ $s->{max} } ] : undef; }

sub _push {
    my ( $s, $row, $value ) = @_;
    if ( !_finite($value) ) { $s->{failed}++; return; }
    $s->{count}++;
    my $delta = $value - $s->{mean};
    $s->{mean} += $delta / $s->{count};
    $s->{m2}   += $delta * ( $value - $s->{mean} );
    $s->{min} = [ $row, $value ] if !defined $s->{min} || $value < $s->{min}[1];
    $s->{max} = [ $row, $value ] if !defined $s->{max} || $value > $s->{max}[1];
    return;
}

sub summary_merge {
    my ( $into, $other ) = @_;

    # Snapshot permits a self merge and keeps the source arrays independent.
    my %b = %{$other};
    $into->{failed} += $b{failed};
    for my $key (qw(min max)) {
        my ( $a, $v ) = ( $into->{$key}, $b{$key} );
        next if !defined $v;
        my $better = !defined $a || ( $key eq 'min' ? $v->[1] < $a->[1] : $v->[1] > $a->[1] );
        $into->{$key} = [ @{$v} ]
            if $better || ( $v->[1] == $a->[1] && $v->[0] < $a->[0] );
    }
    return $into if !$b{count};
    if ( !$into->{count} ) {
        @{$into}{qw(count mean m2)} = @b{qw(count mean m2)};
        return $into;
    }
    my $n     = $into->{count} + $b{count};
    my $delta = $b{mean} - $into->{mean};
    $into->{mean} += $delta * ( $b{count} / $n );
    $into->{m2}   += $b{m2} + $delta * $delta * ( $into->{count} * $b{count} / $n );
    $into->{count} = $n;
    return $into;
}

sub _validate_call {
    my ( $id, $inputs, $outputs, $status, $rows ) = @_;
    _invalid( 'function', 'unknown bulk function' ) if bulk_shape($id) < 0;
    _invalid( 'inputs',   'wrong number of input columns' )
        if ref $inputs ne 'ARRAY' || @{$inputs} != $INPUTS[$id];
    _invalid( 'outputs', 'wrong number of output columns' )
        if defined $outputs && ( ref $outputs ne 'ARRAY' || @{$outputs} != $OUTPUTS[$id] );
    _invalid( 'rows', 'must be a nonnegative integer' )
        if !_finite($rows) || $rows < 0 || $rows != int($rows);
    for my $col ( @{$inputs} ) {
        _invalid( 'inputs', 'wrong column length' )
            if ref $col ne 'ARRAY' || ( @{$col} != 1 && @{$col} != $rows );
    }
    for my $col ( @{ $outputs // [] } ) {
        _invalid( 'outputs', 'wrong column length' ) if ref $col ne 'ARRAY' || @{$col} != $rows;
    }
    _invalid( 'row_status', 'wrong column length' )
        if defined $status && ( ref $status ne 'ARRAY' || @{$status} != $rows );
    return;
}

sub _unit {
    my ($index) = @_;
    my $units = Math::RiceMath::UnitsGlue::Lookup::units();
    return "${ERR}::UnknownUnit"->new( position => 0 )->throw
        if !_finite($index) || $index < 0 || $index != int($index) || $index >= @{$units};
    return $units->[$index]->unit;
}

sub _row {
    my ( $id, $args ) = @_;
    if ( $id == 2 ) {
        return [ Math::RiceMath::UnitsGlue::Algebra::factor_value( _unit( $args->[0] ) ) ];
    }
    my ( $value, $dev, $from, $to ) = $id == 1 ? @{$args} : ( $args->[0], 0, @{$args}[ 1, 2 ] );
    _invalid( 'std_dev', 'must be finite and nonnegative' )
        if $id == 1 && ( !_finite($dev) || $dev < 0 );
    _invalid( 'value', 'must be finite' ) if !_finite($value);
    my ( $f, $t ) = ( _unit($from), _unit($to) );
    if ( $id == 0 ) { return [ Math::RiceMath::UnitsGlue::Convert::convert( $value, $f, $t ) ]; }
    my $out
        = Math::RiceMath::UnitsGlue::Convert::convert_measured(
        { value => $value, std_dev => $dev },
        $f, $t );
    return [ @{$out}{qw(value std_dev)} ];
}

sub _status {
    my ( $error, $table ) = @_;
    croak $error if !blessed($error) || !$error->isa($ERR);
    my %codes
        = $table
        ? (
        InvalidInput      => 1,
        Syntax            => 2,
        UnknownUnit       => 3,
        PrefixNotAllowed  => 4,
        AffineInCompound  => 5,
        DimensionMismatch => 6,
        NoValue           => 7
        )
        : ( InvalidInput => 1, DimensionMismatch => 2, NoValue => 3, UnknownUnit => 4 );
    return $codes{ $error->kind } // ( $table ? 10 : 5 );
}

sub call_batch {
    my ( $id, $inputs, $outputs, $status ) = @_;
    _invalid( 'outputs',    'must be an array reference' ) if ref $outputs ne 'ARRAY';
    _invalid( 'row_status', 'must be an array reference' ) if ref $status ne 'ARRAY';
    return call_batch_stats( $id, $inputs, $outputs, $status,
        { rows => scalar @{$status}, first_row => 0 } );
}

sub _check_summary {
    my ($s) = @_;
    _invalid( 'summary', 'must be made by summary_init' )
        if ref $s ne 'HASH' || grep { !exists $s->{$_} } qw(count failed mean m2 min max);
    return;
}

sub _check_stats {
    my ( $s, $first, $rows ) = @_;
    return                                               if !defined $s;
    _invalid( 'statistics', 'must be a hash reference' ) if ref $s ne 'HASH';
    _check_summary( $s->{summary} )                      if defined $s->{summary};
    _invalid( 'limits', 'must be an array reference' )
        if defined $s->{limits} && ref $s->{limits} ne 'ARRAY';
    for my $limit ( @{ $s->{limits} // [] } ) {
        _invalid( 'limits', 'each limit must be a hash reference' ) if ref $limit ne 'HASH';
        _invalid( 'limits', 'limit must be finite' )                if !_finite( $limit->{limit} );
    }
    if ( my $h = $s->{histogram} ) {
        _invalid( 'histogram', 'must be a hash reference' ) if ref $h ne 'HASH';
        _invalid( 'histogram', 'finite ordered edges and nonempty counts required' )
            if !_finite( $h->{low} )
            || !_finite( $h->{high} )
            || $h->{low} >= $h->{high}
            || !_finite( $h->{high} - $h->{low} )
            || ref $h->{counts} ne 'ARRAY'
            || !@{ $h->{counts} };
    }
    _check_groups( $s->{groups}, $first, $rows );
    return;
}

sub _check_groups {
    my ( $groups, $first, $rows ) = @_;
    if ( my $g = $groups ) {
        _invalid( 'groups', 'must be a hash reference' ) if ref $g ne 'HASH';
        _invalid( 'groups', 'ids and summaries must be arrays' )
            if ref $g->{ids} ne 'ARRAY' || ref $g->{summaries} ne 'ARRAY';
        _invalid( 'groups', 'too few group numbers' ) if @{ $g->{ids} } < $first + $rows;
        _check_summary($_) for @{ $g->{summaries} };
        for my $index ( 0 .. $#{ $g->{ids} } ) {
            my $id = $g->{ids}[$index];
            _invalid( 'groups', 'group out of range' )
                if !_finite($id) || $id != int($id) || $id < 0 || $id >= @{ $g->{summaries} };
        }
    }
    return;
}

sub _record {
    my ( $s, $row, $value ) = @_;
    return                               if !defined $s;
    _push( $s->{summary}, $row, $value ) if defined $s->{summary};
    if ( my $g = $s->{groups} ) { _push( $g->{summaries}[ $g->{ids}[$row] ], $row, $value ); }
    return if !_finite($value);
    for my $limit ( @{ $s->{limits} // [] } ) {
        $limit->{ $value < $limit->{limit} ? 'below' : 'at_or_above' }++;
    }
    if ( my $h = $s->{histogram} ) {
        if    ( $value < $h->{low} )   { $h->{below}++; }
        elsif ( $value >= $h->{high} ) { $h->{above}++; }
        else {
            my $bins = scalar @{ $h->{counts} };
            my ( $lo, $hi ) = ( 0, $bins - 1 );
            while ( $lo < $hi ) {
                my $mid  = $lo + int( ( $hi - $lo + 1 ) / 2 );
                my $edge = $h->{low} + ( $h->{high} - $h->{low} ) * $mid / $bins;
                if   ( $edge <= $value ) { $lo = $mid; }
                else                     { $hi = $mid - 1; }
            }
            my $i = $lo;
            $h->{counts}[$i]++;
        }
    }
    return;
}

sub call_batch_stats {
    my ( $id, $inputs, $outputs, $status, $options ) = @_;
    $options //= {};
    _invalid( 'options',    'must be a hash reference' ) if ref $options ne 'HASH';
    _invalid( 'row_status', 'must be an array reference' )
        if defined $status && ref $status ne 'ARRAY';
    my $rows  = $options->{rows}      // ( defined $status ? scalar @{$status} : undef );
    my $first = $options->{first_row} // 0;
    my $stats = $options->{statistics};
    _validate_call( $id, $inputs, $outputs, $status, $rows );
    _invalid( 'first_row', 'must be a nonnegative integer' )
        if !_finite($first) || $first < 0 || $first != int($first);
    _invalid( 'statistics', 'wrong number of result columns' )
        if defined $stats && ( ref $stats ne 'ARRAY' || @{$stats} != $OUTPUTS[$id] );
    _check_stats( $_, $first, $rows ) for @{ $stats // [] };

    for my $row ( 0 .. $rows - 1 ) {
        my @args   = map { $_->[ @{$_} == 1 ? 0 : $row ] } @{$inputs};
        my $values = eval { _row( $id, \@args ) };
        my $error  = $@;
        my $code   = 0;
        if ($error) { $code = _status( $error, 0 ); $values = [ ($NAN) x $OUTPUTS[$id] ]; }
        for my $col ( 0 .. $OUTPUTS[$id] - 1 ) {
            $outputs->[$col][$row] = $values->[$col]                  if defined $outputs;
            _record( $stats->[$col], $first + $row, $values->[$col] ) if defined $stats;
        }
        $status->[$row] = $code if defined $status;
    }
    return;
}

sub _compatible {
    my ( $a, $b ) = @_;
    for my $part (qw(summary histogram groups)) {
        _invalid( 'statistics', 'parts differ' ) if defined $a->{$part} != defined $b->{$part};
    }
    my ( $al, $bl ) = ( $a->{limits} // [], $b->{limits} // [] );
    _invalid( 'limits', 'limits differ' ) if @{$al} != @{$bl};
    for my $i ( 0 .. $#{$al} ) {
        _invalid( 'limits', 'limits differ' )
            if pack( 'd', $al->[$i]{limit} ) ne pack( 'd', $bl->[$i]{limit} );
    }
    if ( my $h = $a->{histogram} ) {
        my $o = $b->{histogram};
        _invalid( 'histogram', 'edges or bins differ' )
            if pack( 'd', $h->{low} ) ne pack( 'd', $o->{low} )
            || pack( 'd', $h->{high} ) ne pack( 'd', $o->{high} )
            || @{ $h->{counts} } != @{ $o->{counts} };
    }
    _invalid( 'groups', 'group counts differ' )
        if $a->{groups} && @{ $a->{groups}{summaries} } != @{ $b->{groups}{summaries} };
    return;
}

sub stats_merge {
    my ( $into, $other ) = @_;
    _check_stats( $into,  0, 0 );
    _check_stats( $other, 0, 0 );
    _compatible( $into, $other );
    summary_merge( $into->{summary}, $other->{summary} ) if defined $into->{summary};
    my ( $al, $bl ) = ( $into->{limits} // [], $other->{limits} // [] );
    for my $i ( 0 .. $#{$al} ) {
        $al->[$i]{$_} += $bl->[$i]{$_} for qw(below at_or_above);
    }
    if ( my $h = $into->{histogram} ) {
        my $o = $other->{histogram};
        $h->{$_} += $o->{$_} for qw(below above);
        for my $i ( 0 .. $#{ $h->{counts} } ) { $h->{counts}[$i] += $o->{counts}[$i]; }
    }
    if ( my $g = $into->{groups} ) {
        for my $i ( 0 .. $#{ $g->{summaries} } ) {
            summary_merge( $g->{summaries}[$i], $other->{groups}{summaries}[$i] );
        }
    }
    return $into;
}

sub convert_table {
    my ( $values, $from, $to ) = @_;
    _invalid( 'from_units', 'must have one unit per value' )
        if ref $values ne 'ARRAY' || ref $from ne 'ARRAY' || @{$values} != @{$from};
    my $target = Math::RiceMath::UnitsGlue::Parse::parse_unit($to);
    my ( @out, @errors, @status );
    my $summary
        = { converted => 0, failed => 0, first_failed => undef, dimension => $target->dimension };
    for my $row ( 0 .. $#{$values} ) {
        my $value = eval {
            my $unit = Math::RiceMath::UnitsGlue::Parse::parse_unit( $from->[$row] );
            _invalid( 'value', 'must be finite' ) if !_finite( $values->[$row] );
            Math::RiceMath::UnitsGlue::Convert::convert( $values->[$row], $unit, $target );
        };
        my $error = $@;
        if ($error) {
            push @status, _status( $error, 1 );
            push @out,    $NAN;
            push @errors, $error;
            $summary->{failed}++;
            $summary->{first_failed} //= $row;
        }
        else { push @out, $value; push @status, 0; push @errors, undef; $summary->{converted}++; }
    }
    return { values => \@out, errors => \@errors, status => \@status, %{$summary} };
}

1;

__END__

=head1 NAME

Math::RiceMath::UnitsGlue::Bulk - column conversions and running statistics

=head1 SYNOPSIS

    use Math::RiceMath::UnitsGlue::Bulk qw(bulk_find bulk_shape);
    my $shape = bulk_shape(bulk_find('convert'));

=head1 DESCRIPTION

Pure Perl column operations. See L<Math::RiceMath::UnitsGlue> for the public
calls. Input columns have one element (broadcast) or one element per row.
Statistics use the update and merge operation order of the shared number
crate. The sample standard deviation divides the sum of squares by n - 1.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

=cut
