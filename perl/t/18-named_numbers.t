package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec ();
use FindBin    ();
use lib File::Spec->catdir( $FindBin::Bin, 'lib' );
use Fixture qw(read_rows error_matches);
use Math::BigInt;
use Math::RiceMath::Sequences
    qw(motzkin schroeder_large schroeder_small zigzag bernoulli genocchi);

# The reference file is read in place; no value is typed in this test.
my $path = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir,
    'tests', 'generated', 'named_numbers.tsv' );
plan skip_all => 'repository checkout required' if !-f $path;
my $rows = read_rows($path);

my $max_u128 = Math::BigInt->new(2)->bpow(128)->bsub(1);
sub _fits { my ($t) = @_; return Math::BigInt->new($t)->babs->bcmp($max_u128) <= 0 }

my %call = (
    motzkin         => \&motzkin,
    schroeder_large => \&schroeder_large,
    schroeder_small => \&schroeder_small,
    zigzag          => \&zigzag,
    bernoulli       => \&bernoulli,
    genocchi        => \&genocchi,
);

# Given each reference row, when the function runs, then the exact value comes back,
# or Overflow when the value does not fit (bernoulli and genocchi stop at n = 38).
my $checked = 0;
for my $row ( @{$rows} ) {
    my $code = $call{ $row->{function} } or next;
    my $n    = $row->{n};
    my $want = $row->{value};
    my $got  = eval { $code->($n) };
    my $err  = $@;
    my $fits = $row->{function} eq 'bernoulli'
        ? !grep { !_fits($_) } split m{/}xms, $want
        : _fits($want);
    my $limited = $row->{function} =~ /\A(?:bernoulli|genocchi)\z/xms && $n > 38;
    if ( ref $err ) {
        ok( error_matches( 'Overflow', $err ) && ( !$fits || $limited ),
            "$row->{function}($n) overflow is allowed" );
        next;
    }
    $checked++;
    is( $got, $want, "$row->{function}($n)" );
}
ok( $checked > 300, "replayed $checked rows" );

# Given the 64-bit form, when the value is above u64, then Overflow comes back.
is( zigzag( 24, 64 ), zigzag(24), 'zigzag 24 fits u64' );
ok( error_matches( 'Overflow', dies { zigzag( 25, 64 ) } ), 'zigzag 25 above u64' );
is( bernoulli(16), '-3617/510', 'B(16)' );

# Given invalid input, when a function runs, then the caller gets the Perl exceptions.
ok( error_matches( 'InvalidInput:n',    dies { motzkin('x') } ),       'bad index' );
ok( error_matches( 'InvalidInput:n',    dies { genocchi(-1) } ),       'negative index' );
ok( error_matches( 'InvalidInput:bits', dies { motzkin( 3, 32 ) } ),   'bad width' );
ok( error_matches( 'Overflow',          dies { bernoulli(64) } ),      'bernoulli overflow' );
ok( error_matches( 'Overflow',          dies { motzkin(201) } ),       'motzkin above the limit' );

done_testing;
