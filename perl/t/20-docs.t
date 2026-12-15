package main;

use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::UnitsGlue ();

my $root = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
my $doc  = File::Spec->catfile( $root, 'docs', 'perl.md' );
plan skip_all => 'repository checkout required' if !-f $doc;
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

ok( -f $doc,    'Perl guide exists' )      or bail_out('missing docs/perl.md');
ok( -f $script, 'checked example exists' ) or bail_out('missing example.pl');
my $text = read_text($doc);
my ($code) = $text =~ m{^\#\#\sQuick\sstart\n.*?^```perl\n(.*?)^```$}xms;
is( $code, read_text($script), 'documented Perl block equals example script' );

my %section;
my @parts = split /^(?=\#\#\#\s)/xms, $text;
for my $part (@parts) {
    my ($title) = $part =~ m{\A\#\#\#\s`(\w+)`}xms;
    $section{$title} = $part if defined $title;
}
my @fields  = ( 'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method' );
my %is_type = map { $_ => 1 }
    qw(Error Dimension Rational Unit Conversion UnitDef Prefix Argument Kind Role);

for my $name (@Math::RiceMath::UnitsGlue::EXPORT_OK) {
    if ( $is_type{$name} ) {
        like( $text, qr{`\Q$name\E`}xms, "page names type function $name" );
        next;
    }
    ok( exists $section{$name}, "own section for $name" ) or next;
    for my $field (@fields) {
        like( $section{$name}, qr{^-\s\*\*\Q$field\E:\*\*}xms, "$name has $field" );
    }
    like(
        $section{$name},
        qr{^\|\sName\s\|\sType\s\|\sUnit\s\|\sMeaning\s\|\sLimits\s\|}xms,
        "$name inputs table"
    );
}
like( $text, qr{<!--\suser-page\s-->\s*\z}xms, 'page ends with the user-page marker' );
like( $text, qr{^\#\#\sInstall\n}xms,          'has Install' );
like( $text, qr{^\#\#\sQuick\sstart\n}xms,     'has Quick start' );
like( $text, qr{^\#\#\sFunctions\n}xms,        'has Functions' );
unlike( $text, qr{^\#\#\s(?:Status|Why\sthis\sroute|Lint\sand\stests)}xms, 'no internal sections' );
for my $banned ( 'dev-0', 'PLAN.md', 'mutants', 'fixture', 'names no overlap' ) {
    unlike( $text, qr{\Q$banned\E}xms, "no banned term $banned" );
}
unlike( $text, qr{route\s[OX]}xms, 'no route term' );

open my $pipe, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "run example: $!";
my @actual = <$pipe>;
close $pipe;
is( $?, 0, 'example exits successfully' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( $prefix, $expected ) = $text =~ m{\A(.*?^\Q$marker\E\n```text\n)(.*?)^```$}xms;
ok( defined $expected && length $expected, 'expected output block is nonempty' );
my @expected = split /(?<=\n)/xms, $expected // q{};
my $start    = defined $prefix ? ( $prefix =~ tr/\n/\n/ ) + 1 : 1;
is( scalar @actual, scalar @expected, 'example output line count' );
my $last_index = @actual > @expected ? $#actual : $#expected;

for my $i ( 0 .. $last_index ) {
    is( $actual[$i], $expected[$i], 'docs/perl.md line ' . ( $start + $i ) );
}

done_testing;

1;
