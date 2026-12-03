package main;

use strict;
use warnings;
use Test2::V0;
use Carp                      qw(croak);
use File::Spec                ();
use FindBin                   ();
use Math::RiceMath::Sequences ();

sub _read {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close $path: $!";
    return $text;
}

my $root   = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $doc    = _read( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );

# Given the guide, when the example runs, then source and every output line agree.
my @blocks = $doc =~ /^```perl\n(.*?)^```[ \t]*$/gxms;
is( scalar @blocks, 1,              'one complete Perl example block' );
is( $blocks[0],     _read($script), 'Perl block equals the complete example script' );
my $marker  = '<!-- expected output of perl/examples/example.pl -->';
my @outputs = $doc =~ /^\Q$marker\E\n\n```text\n(.*?)^```[ \t]*$/gxms;
is( scalar @outputs, 1, 'one output block immediately after the marker' );
open my $pipe, '-|', $^X, "-I$root/perl/lib", $script or croak "example: $!";
my $actual = do { local $/ = undef; <$pipe> };
ok( close($pipe), 'example exits successfully' );
my @expected = split /\n/xms, $outputs[0] // q{}, -1;
my @actual   = split /\n/xms, $actual     // q{}, -1;
is( scalar @actual, scalar @expected, 'output line count including final newline' );
my ($prefix) = split /\Q$marker\E/xms, $doc, 2;
my $line     = 4 + ( $prefix =~ tr/\n/\n/ );

for my $i ( 0 .. $#expected ) {
    is( $actual[$i], $expected[$i], 'docs/perl.md line ' . ( $line + $i ) );
}

# Given every export, when reading the API table, then its arguments and result are named.
for my $name (@Math::RiceMath::Sequences::EXPORT_OK) {
    like( $doc, qr/^\|\s*`\Q$name\E`\s*\|[^\n|]+\|[^\n|]+\|/xms, "API table: $name" );
}

done_testing;

1;
