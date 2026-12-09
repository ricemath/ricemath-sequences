# Perl

## Status

`perl/` provides `Math::RiceMath::Sequences` version 0.1.1. It is not on CPAN.
The distribution is licensed MIT OR Apache-2.0. Nothing is uploaded by the gate.

## Why this route

This is a pure-Perl port of all 38 sequence functions. It needs no compiler,
Rust library, FFI, or runtime dependency outside the Perl core. Core
`Math::BigInt` supports exact intermediate arithmetic. The port retains the
Rust integer domains and checked overflow rules; it does not offer unbounded
sequence results. Generated fixture replay and independent property tests
check the port against the same definitions as the Rust crate.

## Setup

Use Perl 5.20 or later. From the repository root, run directly from the checkout:

```sh
perl -Iperl/lib perl/examples/example.pl
```

Import only the functions you need with
`use Math::RiceMath::Sequences qw(fibonacci);`. Nothing is exported by default.
For a local installation into a caller-chosen prefix, run from `perl/`:

```sh
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make test
make install
```

Tests require `Test2::V0`; runtime use requires only core modules. The test suite
uses the surrounding checkout's Cargo version, fixtures, and documentation, so
run it from a complete checkout. Add the installation's `lib/perl5` directory to
`PERL5LIB` when using that prefix. `make distcheck` and `make dist` check and
package the distribution without publishing it.

## API

All quantities are dimensionless integers. Large inputs should be quoted decimal
strings, so Perl does not first round them through floating point. Keep large
results as decimal strings; use `Math::BigInt` for subsequent exact arithmetic.
Here `u32`, `u64`, and `u128` mean unsigned integers below `2**32`, `2**64`, and
`2**128`; `i128` means `-2**127` through `2**127-1`. Unsigned sequence results
use the u128 range; primes and arithmetic inputs use u64 unless stated otherwise.

`a`, `b`, `seq`, `coeffs`, `init`, `out`, and `work` are array references.
Allocate the output and scratch lengths before calling, for example
`my @out = (0) x 5;`. Pass separate input, output, and scratch arrays.
Prefix functions fill the supplied array's length and accept an empty array.
Transforms write only the input-length prefix; unused output tails stay unchanged.
Fill functions return no value. Membership functions return an index or `undef`;
use `defined` because index zero is valid. Recurrence discovery returns an order,
where zero is valid, or `undef` for an unsuccessful integer guess.

| Function | Arguments (in order) | Result or written output |
|---|---|---|
| `fibonacci` | `n: u32` | F(n), exact decimal string; F(0) = 0 |
| `lucas` | `n: u32` | L(n), exact decimal string; L(0) = 2 |
| `fibonacci_into` | `out` | Decimal strings F(0), F(1), ... |
| `fibonacci_index` | `x: u128` | First matching index or `undef`; 1 maps to index 1 |
| `binomial` | `n: u64, k: u64` | C(n,k), decimal string; zero if k > n |
| `catalan` | `n: u32` | Catalan number, decimal string |
| `bell` | `n: u32` | Set partition count, decimal string |
| `stirling2` | `n: u32 <= 65535, k: u32` | Partitions into k nonempty sets, decimal string; zero if k > n |
| `stirling1` | `n: u32 <= 65535, k: u32` | Permutations with k cycles (unsigned), decimal string; zero if k > n |
| `factorial` | `n: u32` | n!, decimal string |
| `double_factorial` | `n: u32` | n!!, decimal string; 0!! = 1 |
| `subfactorial` | `n: u32` | Derangement count !n, decimal string; !0 = 1 |
| `polygonal` | `s: u32 >= 3, n: u64` | Polygonal term, decimal string |
| `pyramidal` | `s: u32 >= 3, n: u64` | Sum of polygonal layers through n, decimal string |
| `polygonal_index` | `s: u32 >= 3, x: u64` | Matching index or `undef`; zero maps to zero |
| `partitions_into` | `out` | Partition counts p(0), p(1), ... as decimal strings; length <= 1459 |
| `distinct_partitions_into` | `out` | Distinct-part counts q(0), q(1), ... as decimal strings; length <= 2822 |
| `is_prime` | `n: u64` | Boolean primality result |
| `next_prime` | `n: u64` | Smallest prime strictly above n, decimal string |
| `prev_prime` | `n: u64` | Largest prime strictly below n, decimal string |
| `primes_into` | `out` | First primes starting at 2, as decimal strings |
| `nth_prime` | `n: u32 >= 1` | One-based nth prime, decimal string |
| `totient` | `n: u64 >= 1` | Euler totient, decimal string |
| `mobius` | `n: u64 >= 1` | Moebius value -1, 0, or 1 |
| `divisor_count` | `n: u64 >= 1` | Positive divisor count, decimal string |
| `divisor_sigma` | `k: u32, n: u64 >= 1` | Sum of kth powers of divisors, u128 decimal string |
| `omega` | `n: u64 >= 1` | Distinct prime-factor count |
| `big_omega` | `n: u64 >= 1` | Prime-factor count with multiplicity |
| `binomial_transform` | `a: i128[], out` | Signed decimal strings; N <= 128, out length >= N |
| `inverse_binomial_transform` | `a: i128[], out` | Inverse binomial transform; N <= 128, out length >= N |
| `mobius_transform` | `a: i128[], out` | Signed Moebius-weighted divisor sums; out length >= N |
| `inverse_mobius_transform` | `a: i128[], out` | Signed divisor sums; out length >= N |
| `euler_transform` | `a: i128[], out, work` | Signed Euler product coefficients; out and work lengths >= N |
| `inverse_euler_transform` | `b: i128[], out, work` | Signed Euler exponents; out and work lengths >= N |
| `berlekamp_massey` | `seq: u64[], p: prime u64, out, work` | Order L; first L output coefficients as decimal residues; out >= N, work >= 2*N+2 |
| `linear_recurrence_nth` | `coeffs: i128[], init: i128[], n: u64, work` | Exact signed decimal term; L > 0, init length L, work >= L |
| `linear_recurrence_nth_mod` | `coeffs: u64[], init: u64[], n: u64, p: u64 >= 2, work` | Decimal term modulo p; L > 0, init length L, work >= 4*L |
| `guess_linear_recurrence` | `seq: i128[], out, work` | Order L or `undef`; first L signed decimal coefficients; out >= N, work >= 5*N+2 |

N is the input sequence length; L is the coefficient count for recurrence
term evaluation. Modular sequence entries and coefficients must be below p.
The modular term function accepts composite p; Berlekamp-Massey requires a prime.
Coefficients describe `a_i = c_1*a_(i-1) + ... + c_L*a_(i-L)`; `init` holds
`a_0` through `a_(L-1)`. Empty or zero discovery sequences have order zero.
An integer guess must verify against all input terms with `2*L <= N`.

Binomial transforms use indices starting at zero. Moebius and Euler transforms
use mathematical indices starting at one, stored at Perl array offset zero.
Euler division truncates toward zero. Signed transforms, exact recurrence terms,
and guess verification check intermediate products and partial sums in the
Rust order: overflow may occur before cancellation even if the final term fits.
The exact recurrence term function takes n steps; use the modular function for
large indices. For function methods and further input rules, consult the POD in
`perl/lib/Math/RiceMath/Sequences/` and the [Rust function index](../README.md#function-index).

## Errors

Calls throw objects derived from `Math::RiceMath::Sequences::Error`:

| Class suffix | Meaning | Fields |
|---|---|---|
| `InvalidInput` | Domain violation or short buffer | `name`, `reason` |
| `Overflow` | Result or required intermediate exceeds its checked range | `reason` |
| `NoValue` | No prime below n when n <= 2 | `reason` |

Full class names have prefix `Math::RiceMath::Sequences::Error::`.
Catch with `eval`, save `$@` immediately, and test `ref $error` followed by
`$error->isa(...)`, as in the example. Methods `kind`, `name`, `reason`, and
`message` expose the details; stringification supplies a readable message.
No global error state is maintained. After a failed fill or transform, treat
output and scratch contents as unspecified. A missing membership or integer
recurrence guess is `undef`, a successful absence rather than an exception.

## Lint and tests

Run the complete gate from the checkout root:

```sh
nice -n 10 tools/gate.sh
```

Its Perl steps compile every `.pm`, `.t`, `.pl`, and `Makefile.PL` with
`perl -Iperl/lib -c`, check module POD with `podchecker -warnings -warnings`,
run `perlcritic --profile perl/.perlcriticrc` at severity 3, compare each file
with `perltidy --profile=perl/.perltidyrc -st`, and run
`prove -I perl/lib -r perl/t`. Optional unavailable tools are reported as skipped.
Test2::V0 is required to execute the Perl tests rather than skip them.
A lint exception must use `## no critic (Policy::Name) -- reason` with a specific
policy and a reason; unrestricted suppression is forbidden.

`perl/t/20-docs.t` compares the full script and output below and checks every
exported function has an API row. Output mismatches name the document line.
`perl/t/21-dist.t` copies distribution files to a temporary directory outside
the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`, and
checks the resulting tarball contents. It skips with a reason if make is absent.
Temporary build artifacts are cleaned without writing into the checkout.
The gate finishes with `GATE GREEN` on success.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the checkout root.
This is the complete script:

```perl
#!/usr/bin/env perl

package main;

use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::Sequences
    qw(fibonacci binomial totient primes_into binomial_transform prev_prime);

print 'F(20) = ',       fibonacci(20),     "\n" or croak "print: $!";
print 'C(10, 3) = ',    binomial( 10, 3 ), "\n" or croak "print: $!";
print 'totient(12) = ', totient(12),       "\n" or croak "print: $!";
my @primes = (0) x 5;
primes_into( \@primes );
print 'primes = ', join( ', ', @primes ), "\n" or croak "print: $!";
my @transformed = (0) x 4;
binomial_transform( [ 1, 1, 1, 1 ], \@transformed );
print 'binomial transform = ', join( ', ', @transformed ), "\n" or croak "print: $!";

my $success = eval { prev_prime(2); 1 };
my $error   = $@;
if ( !$success && ref $error && $error->isa('Math::RiceMath::Sequences::Error::NoValue') ) {
    print 'prev_prime(2): ', $error->kind, "\n" or croak "print: $!";
}
else { croak 'expected NoValue from prev_prime(2)' }

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
F(20) = 6765
C(10, 3) = 120
totient(12) = 4
primes = 2, 3, 5, 7, 11
binomial transform = 1, 2, 4, 8
prev_prime(2): NoValue
```
