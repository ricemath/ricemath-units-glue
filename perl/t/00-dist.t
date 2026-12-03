package main;

use strict;
use warnings;
use Test2::V0;
use File::Find;
use FindBin qw($Bin);
use File::Spec;
use Carp qw(croak);

my $root  = File::Spec->catdir( $Bin, File::Spec->updir );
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

open my $mfh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
chomp( my @raw = <$mfh> );
my @lines = grep {length} @raw;
close $mfh;
my %listed = map { $_ => 1 } @lines;

for my $f ( sort keys %on_disk ) {
    ok( $listed{$f}, "$f is in MANIFEST" );
}
for my $f ( sort keys %listed ) {
    ok( -e File::Spec->catfile( $root, $f ), "MANIFEST line $f exists" );
}

my $version;
open my $cfh, '<', $cargo or croak "Cargo.toml: $!";
while ( my $line = <$cfh> ) {
    if ( $line =~ m{\Aversion\s*=\s*"([^"]+)"}xms ) { $version = $1; last }
}
close $cfh;

my $loaded = eval { require Math::RiceMath::UnitsGlue; 1 };
ok( $loaded, 'module loads' );
is( $Math::RiceMath::UnitsGlue::VERSION, $version, 'VERSION equals Cargo.toml' );

done_testing;

1;
