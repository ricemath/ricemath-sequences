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

sub _replay_plain {
    my ($reference) = @_;
    if ( !-f $reference ) {
        note 'plain API replay requires the repository; standalone properties still run';
        return;
    }
    open my $fh, '<', $reference or croak "$reference: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    my %call = (
        is_prime_u128        => sub { return is_prime_u128( _integer( $_[0] ) ) },
        radical              => sub { return radical( _integer( $_[0] ) ) },
        prime_count_pin      => sub { return prime_count( _integer( $_[0] ) ) },
        prime_count_work_len => sub { return prime_count_work_len( _integer( $_[0] ) ) },
        abc_quality          => sub {
            return abc_quality( map { _integer($_) } split /,\s*/xms, $_[0] );
        },
        factor_u128_from => sub {
            return factor_u128( map { _integer($_) } split /,\s*/xms, $_[0] );
        },
    );
    my $checked = 0;
    for my $line (@lines) {
        chomp $line;
        my ( $text, $want ) = split /\t/xms, $line;
        next if !defined $want;
        my ( $name, $args ) = $text =~ /\A(\w+)\((.*)\)\z/xms;
        next if !defined $name;
        my $code = $call{$name} or next;
        my $got  = $code->($args);
        $want =~ s/\AOk\((.*)\)\z/$1/xms;

        if ( $name eq 'factor_u128_from' ) {
            my ($rest) = $want =~ /rest:\s*([0-9]+)/xms;
            my @pairs;
            while ( $want =~ /\(([1-9][0-9]*),\s*([1-9][0-9]*)\)/gxms ) {
                push @pairs, [ "$1", 0 + $2 ];
            }
            $want = { factors => \@pairs, rest => $rest, count => scalar @pairs };
        }
        if ( $name eq 'abc_quality' ) { ok( within_rel( $got, $want, 1e-14 ), $text ) }
        else                          { is( $got, $want, $text ) }
        $checked++;
    }
    ok( $checked >= 10, 'all requested factor and prime-count data rows replayed' );
    return;
}
_replay_plain($path);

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

# Given a wide composite, when the budget is exhausted, then rest preserves it.
my @primes = ( 101, 103, 107, 109, 113, 127, 131, 137, 139, 149 );
my $wide   = Math::BigInt->bone;
$wide->bmul($_) for @primes;
my $limited = factor_u128( $wide, 0 );
is( $limited->{rest},    $wide->bstr, 'zero budget preserves unsplit composite' );
is( $limited->{factors}, [],          'zero budget finds no factor above the trial primes' );

# Given enough work, when the same input is factored, then its complete prime pairs return.
my $complete = factor_u128( $wide, 1000 );
is( $complete->{rest},    '1',                             'Brent search completes' );
is( $complete->{factors}, [ map { [ "$_", 1 ] } @primes ], 'ascending factors' );
my $probable = Math::BigInt->bone->blsft(127)->bdec;
is( factor_u128( $probable, 0 )->{factors},
    [ [ $probable->bstr, 1 ] ],
    'probable prime requires no search budget'
);
my $u64_limit = Math::BigInt->bone->blsft(64);
is( prime_count_work_len( $u64_limit->copy->bdec ),
    Math::BigInt->bone->blsft(33)->bstr,
    'work length at the u64 maximum is exact'
);
is( is_prime_u128($u64_limit), 'Composite', 'u64 boundary is composite' );
my $square = Math::BigInt->new('4294967311')->bpow(2);
is( is_prime_u128($square), 'Composite', 'wide square is composite' );
is( factor_u128( $square, 0 )->{factors},
    [ [ '4294967311', 2 ] ],
    'wide square splits without a search budget'
);

sub _invalid_inputs {

    # Given invalid inputs, when called, then typed exceptions identify the argument.
    for my $bad ( undef, '-1', '1.5', 'NaN', Math::BigInt->bone->blsft(128)->bstr ) {
        ok( error_matches( 'InvalidInput:n', dies { is_prime_u128($bad) } ), 'invalid wide input' );
    }
    ok( error_matches( 'InvalidInput:n',         dies { factor_u128( 0, 0 ) } ), 'zero factors' );
    ok( error_matches( 'InvalidInput:max_steps', dies { factor_u128( 1, -1 ) } ),
        'negative budget' );
    ok( error_matches( 'InvalidInput:x', dies { prime_count(-1) } ), 'negative count input' );
    ok( error_matches( 'InvalidInput:x', dies { prime_count_work_len('x') } ),
        'invalid work input' );
    ok( error_matches( 'InvalidInput:c', dies { abc_quality( 1, 1, 3 ) } ), 'wrong sum' );
    ok( error_matches( 'InvalidInput:b', dies { abc_quality( 2, 2, 4 ) } ), 'not coprime' );
    ok( error_matches( 'InvalidInput:a', dies { abc_quality( 0, 1, 1 ) } ), 'zero a' );
    ok( error_matches(
            'Overflow',
            dies { abc_quality( Math::BigInt->bone->blsft(64)->bdec, 1, 0 ) }
        ),
        'sum overflow precedes sum comparison'
    );

    return;
}
_invalid_inputs();

done_testing;
1;
