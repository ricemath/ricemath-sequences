package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Spec ();
use FindBin    ();
use Math::BigInt;
use lib File::Spec->catdir( $FindBin::Bin, 'lib' );
use Fixture                   qw(read_rows error_matches within_rel);
use Math::RiceMath::Sequences qw(factor_u128 is_prime_u128 radical abc_quality
    prime_count prime_count_work_len);

sub _integer {
    my ($text) = @_;
    $text =~ s/_//gxms;
    my $value = Math::BigInt->bone;
    for my $part ( split /\s*\*\s*/xms, $text ) {
        if ( $part =~ /\A([0-9]+)u64[.]pow\(([0-9]+)\)\z/xms ) {
            $value->bmul( Math::BigInt->new($1)->bpow($2) );
        }
        else { $value->bmul($part) }
    }
    return $value->bstr;
}

# Given generated plain API rows, when Perl runs them, then the outcomes agree.
my $path = File::Spec->catfile( $FindBin::Bin, File::Spec->updir,
    File::Spec->updir, 'tests', 'data', 'plain_api.tsv' );
if ( -f $path ) {
    open my $fh, '<', $path or croak "$path: $!";
    my $checked = 0;
    while ( my $line = <$fh> ) {
        chomp $line;
        my ( $call, $want ) = split /\t/xms, $line;
        next if !defined $want;
        if ( $call =~ /\Ais_prime_u128\((.*)\)\z/xms ) {
            is( is_prime_u128( _integer($1) ), $want, $call );
        }
        elsif ( $call =~ /\Aradical\((.*)\)\z/xms ) {
            my $n = _integer($1);
            $want =~ s/\AOk\((.*)\)\z/$1/xms;
            is( radical($n), $want, $call );
        }
        elsif ( $call =~ /\Aabc_quality\((.*)\)\z/xms ) {
            my @args = map { _integer($_) } split /,\s*/xms, $1;
            $want =~ s/\AOk\((.*)\)\z/$1/xms;
            ok( within_rel( abc_quality(@args), $want, 1e-14 ), $call );
        }
        elsif ( $call =~ /\Afactor_u128_from\((.*),\s*([0-9_]+)\)\z/xms ) {
            my ( $n, $steps ) = ( _integer($1), _integer($2) );
            my ($rest) = $want =~ /rest:\s*([0-9]+)/xms;
            my @pairs;
            while ( $want =~ /\(([1-9][0-9]*),\s*([1-9][0-9]*)\)/gxms ) {
                push @pairs, [ "$1", 0 + $2 ];
            }
            my $got = factor_u128( $n, $steps );
            is( $got, { factors => \@pairs, rest => $rest, count => scalar @pairs }, $call );
        }
        elsif ( $call =~ /\Aprime_count_pin\((.*)\)\z/xms ) {
            my $x = _integer($1);
            $want =~ s/\AOk\((.*)\)\z/$1/xms;
            is( prime_count($x), $want, $call );
        }
        elsif ( $call =~ /\Aprime_count_work_len\((.*)\)\z/xms ) {
            is( prime_count_work_len( _integer($1) ), $want, $call );
        }
        else {next}
        $checked++;
    }
    close $fh or croak "close: $!";
    ok( $checked >= 10, 'all requested factor and prime-count data rows replayed' );
}
else { note 'plain API replay requires the repository; standalone properties still run' }

# Given shipped exact primality rows, when the wide test runs, then the u64 result is exact.
my $rows = read_rows( File::Spec->catfile( $FindBin::Bin, 'fixtures', 'values.tsv' ) );
for my $row ( @{$rows} ) {
    next if $row->{function} ne 'is_prime' || $row->{error};
    is( is_prime_u128( $row->{args} ),
        $row->{o} eq 'true' ? 'Prime' : 'Composite',
        "wide primality $row->{args}"
    );
}

# Given small numbers, when counted, then prime_count changes exactly at primes.
my $count = 0;
for my $n ( 0 .. 80 ) {
    $count++ if is_prime_u128($n) eq 'Prime';
    is( prime_count($n), "$count", "prime count at $n" );
    my $root = Math::BigInt->new($n)->bsqrt;
    is( prime_count_work_len($n), $root->binc->bmul(2)->bstr, "work length at $n" );
}

# Given a factorization, when reconstructed, then factors times rest equal the input.
for my $n ( '1', '360', Math::BigInt->bone->blsft(100)->bstr,
    Math::BigInt->new(101)->bpow(16)->bstr )
{
    my $got     = factor_u128( $n, 0 );
    my $product = Math::BigInt->new( $got->{rest} );
    for my $pair ( @{ $got->{factors} } ) {
        $product->bmul( Math::BigInt->new( $pair->[0] )->bpow( $pair->[1] ) );
    }
    is( $product->bstr, $n,                          "factor reconstruction $n" );
    is( $got->{count},  scalar @{ $got->{factors} }, 'factor count' );
}

# Given invalid inputs, when called, then typed exceptions identify the argument.
for my $bad ( undef, '-1', '1.5', 'NaN', Math::BigInt->bone->blsft(128)->bstr ) {
    ok( error_matches( 'InvalidInput:n', dies { is_prime_u128($bad) } ), 'invalid wide input' );
}
ok( error_matches( 'InvalidInput:n',         dies { factor_u128( 0, 0 ) } ),  'zero factors' );
ok( error_matches( 'InvalidInput:max_steps', dies { factor_u128( 1, -1 ) } ), 'negative budget' );
ok( error_matches( 'InvalidInput:x', dies { prime_count(-1) } ),           'negative count input' );
ok( error_matches( 'InvalidInput:x', dies { prime_count_work_len('x') } ), 'invalid work input' );
ok( error_matches( 'InvalidInput:c', dies { abc_quality( 1, 1, 3 ) } ),    'wrong sum' );
ok( error_matches( 'InvalidInput:b', dies { abc_quality( 2, 2, 4 ) } ),    'not coprime' );
ok( error_matches( 'InvalidInput:a', dies { abc_quality( 0, 1, 1 ) } ),    'zero a' );
ok( error_matches( 'Overflow', dies { abc_quality( Math::BigInt->bone->blsft(64)->bdec, 1, 0 ) } ),
    'sum overflow precedes sum comparison'
);

done_testing;
1;
