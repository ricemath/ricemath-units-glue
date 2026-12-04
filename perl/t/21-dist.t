package main;

use strict;
use warnings;
use Test2::V0;
use Carp           qw(croak);
use Cwd            qw(getcwd);
use File::Copy     qw(copy);
use File::Path     qw(make_path);
use File::Basename qw(dirname);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use Archive::Tar;
use Math::RiceMath::UnitsGlue ();

my ($make) = grep { -f $_ && -x _ }
    map { File::Spec->catfile( $_, 'make' ) } File::Spec->path;
plan skip_all => 'make is not available' if !$make;
$make = File::Spec->rel2abs($make);
my $root = File::Spec->catdir( $Bin, File::Spec->updir );
open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
chomp( my @manifest = <$fh> );
close $fh or croak "close MANIFEST: $!";
my %listed = map { $_ => 1 } @manifest;

for my $file (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
    ok( $listed{$file}, "$file is shipped" );
}

my $temp = tempdir( CLEANUP => 1, TMPDIR => 1 );
for my $file (@manifest) {
    my $target = File::Spec->catfile( $temp, $file );
    make_path( dirname($target) );
    copy( File::Spec->catfile( $root, $file ), $target ) or croak "copy $file: $!";
}

sub run_command {
    my (@command) = @_;
    open my $pipe, '-|', @command or croak "run $command[0]: $!";
    my @output = <$pipe>;
    close $pipe;
    my $status = $?;
    is( $status, 0, join q{ }, @command );
    diag @output if $status;
    return $status == 0;
}

my $cwd = getcwd();
chdir $temp or croak "chdir temporary dist: $!";
my $completed = eval {
    run_command( $^X,   'Makefile.PL' ) or croak 'Makefile.PL failed';
    run_command( $make, 'distcheck' )   or croak 'distcheck failed';
    run_command( $make, 'dist' )        or croak 'dist failed';
    my @archives = glob 'Math-RiceMath-UnitsGlue-*.tar.gz';
    is( scalar @archives, 1, 'one distribution tarball' );
    my $tar = Archive::Tar->new;
    $tar->read( $archives[0], 1 ) or croak 'read distribution tarball';
    my %shipped = map { $_ => 1 } $tar->list_files;
    my $prefix  = 'Math-RiceMath-UnitsGlue-' . $Math::RiceMath::UnitsGlue::VERSION;

    for my $file (@manifest) {
        ok( $shipped{"$prefix/$file"}, "tarball contains $file" );
    }
    1;
};
my $error = $@;
chdir $cwd or croak "restore working directory: $!";
ok( $completed, 'distribution built entirely outside checkout' );
diag $error if !$completed;

done_testing;

1;
