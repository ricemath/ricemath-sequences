package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Find ();
use File::Spec ();
use FindBin    ();
use version    ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gxms;
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

open my $mh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
my %listed;
while ( my $line = <$mh> ) {
    chomp $line;
    next if $line eq q{};
    $line =~ s/\s.*//xms;
    $listed{$line} = 1;
}
close $mh or croak "close: $!";

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-e File::Spec->catfile( $root, $_ ) } sort keys %listed ],
    [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $ch, '<', $cargo or croak "Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$ch> ) {
    if ( $line =~ /^version\s*=\s*"([^"]+)"/xms ) { $cargo_version = $1; last; }
}
close $ch or croak "close: $!";

require Math::RiceMath::Sequences;
ok( version::is_strict($Math::RiceMath::Sequences::VERSION), 'VERSION is strict CPAN syntax' );
is( $Math::RiceMath::Sequences::VERSION, 'v0.1.1', 'VERSION is v0.1.1' );
is( $Math::RiceMath::Sequences::VERSION, $cargo_version, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Sequences->can('VERSION'), 'the module loads' );

done_testing;

1;
