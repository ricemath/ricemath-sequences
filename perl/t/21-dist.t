package main;

use strict;
use warnings;
use Test2::V0;
use Archive::Tar ();
use Carp         qw(croak);
use Cwd          qw(getcwd);
use File::Copy   qw(copy);
use File::Path   qw(make_path);
use File::Spec   ();
use File::Temp   ();
use FindBin      ();

my ($make) = grep { -f $_ && -x _ } map { File::Spec->catfile( $_, 'make' ) } File::Spec->path;
plan skip_all => 'make is not installed' if !defined $make;
$make = File::Spec->rel2abs($make);
my $root = File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, File::Spec->updir ) );
my $tmp  = File::Temp->newdir( 'sequences-dist-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
my $dest = File::Spec->catdir( "$tmp", 'perl' );
make_path($dest);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
my @manifest;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{};
    $line =~ s/\s.*//xms;
    push @manifest, $line;
}
close $fh or croak "close MANIFEST: $!";

# Given the dist, when packaged, then the checked example and its tests are shipped.
for my $required (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
    ok( scalar( grep { $_ eq $required } @manifest ), "MANIFEST includes $required" );
}
for my $file (@manifest) {
    my @parts  = split m{/}xms, $file;
    my $target = File::Spec->catfile( $dest, @parts );
    pop @parts;
    make_path( File::Spec->catdir( $dest, @parts ) );
    copy( File::Spec->catfile( $root, $file ), $target ) or croak "copy $file: $!";
}

# Given a temporary copy outside the checkout, when make runs, then it builds a tarball.
my $cwd = getcwd();
chdir $dest or croak "chdir $dest: $!";
for my $command ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
    open my $pipe, '-|', @{$command} or croak "run @{$command}: $!";
    my $output  = do { local $/ = undef; <$pipe> };
    my $success = close $pipe;
    ok( $success, "@{$command} succeeds" ) or diag( $output // q{} );
    unlike(
        $output // q{},
        qr/(?:Not\s+in\s+MANIFEST|No\s+such\s+file)/xms,
        "@{$command} has no manifest omissions"
    );
}
opendir my $dh, $dest or croak "opendir: $!";
my @archives = grep {/[.]tar[.]gz\z/xms} readdir $dh;
closedir $dh or croak "closedir: $!";
is( scalar @archives, 1, 'one distribution tarball' );
if (@archives) {
    my $tar = Archive::Tar->new;
    ok( $tar->read( $archives[0], 1 ), 'tarball can be read' );
    my %packed;
    for my $name ( $tar->list_files ) {
        $name =~ s{\A[^/]+/}{}xms;
        $packed{$name} = 1;
    }
    is( [ grep { !$packed{$_} } @manifest ], [], 'tarball contains every manifest entry' );
}
chdir $cwd or croak "restore cwd: $!";

done_testing;

1;
