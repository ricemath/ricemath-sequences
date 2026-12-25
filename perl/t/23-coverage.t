package main;

use strict;
use warnings;
use Test2::V0;
use Carp                      qw(croak);
use File::Spec                ();
use FindBin                   ();
use Math::RiceMath::Sequences ();

my $root   = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $header = File::Spec->catfile( $root, 'capi', 'include', 'ricemath_sequences.h' );
plan skip_all => 'repository checkout required' if !-f $header;
open my $fh, '<', $header or croak "$header: $!";
my @names = map { /\Aint32_t\s+rm_sequences_(\w+)\(/xms ? $1 : () } <$fh>;
close $fh or croak "close: $!";

# Each exception has a reason.
my %except = (
    error_kind           => 'a helper of the C error codes; Perl has exception classes',
    motzkin_u128         => 'the default width of motzkin (second argument bits)',
    schroeder_large_u128 => 'the default width of schroeder_large',
    schroeder_small_u128 => 'the default width of schroeder_small',
    zigzag_u128          => 'the default width of zigzag',
    zigzag_work_len      => 'internal: the Perl functions allocate their own work',
    prime_count          => 'outside the task that added the other named numbers; follow-up row',
    prime_count_work_len => 'internal work size of prime_count; follow-up row',
    is_prime_u128        => 'factor functions: follow-up row for this language',
    factor               => 'factor functions: follow-up row for this language',
    factor_u128          => 'factor functions: follow-up row for this language',
    radical              => 'factor functions: follow-up row for this language',
    abc_quality          => 'factor functions: follow-up row for this language',
);
my %have = map { $_ => 1 } @Math::RiceMath::Sequences::EXPORT_OK;

# Given the C header, when a function is not exported by Perl, then the test names it.
my @missing = grep { !$have{$_} && !exists $except{$_} } @names;
is( \@missing, [], 'every function of the C header is in the Perl module' );
ok( @names > 40, 'the header was read' );
done_testing;
1;
