use strict;
use warnings;
use Test2::V0;
use File::Find;
use FindBin qw($Bin);
use File::Spec;

my $root = File::Spec->catdir( $Bin, File::Spec->updir );
my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $_;
            my $rel = File::Spec->abs2rel( $_, $root );
            $rel =~ s{\\}{/}gxms;
            return if $rel =~ m{\Ablib/auto/|\Ablib/\.}xms;
            $on_disk{$rel} = 1;
        },
    },
    $root
);

open my $mfh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my @lines = grep { length } map { s/\s+\z//xms; $_ } <$mfh>;
close $mfh;
my %listed = map { $_ => 1 } @lines;

for my $f ( sort keys %on_disk ) {
    ok( $listed{$f}, "$f is in MANIFEST" );
}
for my $f ( sort keys %listed ) {
    ok( -e File::Spec->catfile( $root, $f ), "MANIFEST line $f exists" );
}

my $version;
open my $cfh, '<', $cargo or die "Cargo.toml: $!";
while ( my $line = <$cfh> ) {
    if ( $line =~ m{\Aversion\s*=\s*"([^"]+)"}xms ) { $version = $1; last }
}
close $cfh;

require_ok('Math::RiceMath::UnitsGlue');
is( $Math::RiceMath::UnitsGlue::VERSION, $version, 'VERSION equals Cargo.toml' );

done_testing;
