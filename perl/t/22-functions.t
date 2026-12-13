package main;

use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Spec;
use File::Temp qw(tempfile);

my $root = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
my $lib  = File::Spec->catdir( $root, 'perl', 'lib' );
my $doc  = File::Spec->catfile( $root, 'docs', 'perl.md' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close $path: $!";
    return $text;
}

# Run a program text with the module path of the checkout and return its output.
sub run_program {
    my ($code) = @_;
    my ( $fh, $name ) = tempfile( 'doc-example-XXXXXX', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $code or croak "write: $!";
    close $fh or croak "close: $!";
    open my $pipe, '-|', $^X, "-I$lib", $name or croak "run: $!";
    local $/ = undef;
    my $out = <$pipe>;
    close $pipe or croak "example failed: $code";
    return $out;
}

# Remove the two-space list indent of an example inside a function section.
sub undent {
    my ($text) = @_;
    $text =~ s{^[ ]{2}}{}xmsg;
    return $text;
}

my $text = read_text($doc);
my @pairs;
while ( $text =~ m{^[ ]*```perl\n(.*?)^[ ]*```\n\n[ ]*```text\n(.*?)^[ ]*```\n}xmsg ) {
    push @pairs, [ undent($1), undent($2) ];
}

my @sections = $text =~ m{^\#\#\#[ ]`(\w+)`$}xmsg;
my $functions = () = $text =~ m{^\#\#\#[ ]`\w+`\n- \*\*In[ ]plain[ ]words:\*\*}xmsg;
is( scalar @sections, $functions, 'each function section has In plain words' );
for my $label ( 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method' ) {
    my $count = () = $text =~ m{^-[ ]\*\*\Q$label\E:\*\*}xmsg;
    is( $count, scalar @sections, "each function section has $label" );
}
ok( @pairs >= @sections, 'each section has an example with its output' );

for my $pair (@pairs) {
    my ( $code, $expected ) = @{$pair};
    is( run_program($code), $expected, 'example output: ' . ( split /\n/xms, $code )[0] );
}

done_testing;

1;
