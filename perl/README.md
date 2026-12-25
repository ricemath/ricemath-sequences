# Math::RiceMath::Sequences

This pure-Perl library calculates exact integer sequences.
It supplies Fibonacci numbers, combinations, partitions, primes, and divisor functions.
It also supplies sequence transforms and linear recurrences.
Results have checked integer ranges.
The library requires Perl 5.20 or later.
It uses only Perl core modules at runtime.
Tests require `Test2::V0`.

Install the CPAN release with this command:

```sh
cpanm Math::RiceMath::Sequences
```

Use only the functions you need:

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(fibonacci);

print fibonacci(20), "\n";
```

The example prints `6765`.
See the [full Perl guide](https://github.com/ricemath/ricemath-sequences/blob/HEAD/docs/perl.md).

To test an unpacked source distribution, run these commands in its directory:

```sh
perl Makefile.PL
make test
```

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
See `LICENSE` for both license texts and notices.

## Functions not offered yet

The C library has the Motzkin, Schroeder, zigzag, Bernoulli and Genocchi numbers and the prime count. This package does not wrap them yet, because each one needs a caller work buffer of wide integers. Use the C library for them. The functions are: `rm_sequences_motzkin`, `rm_sequences_motzkin_u128`, `rm_sequences_schroeder_large`, `rm_sequences_schroeder_large_u128`, `rm_sequences_schroeder_small`, `rm_sequences_schroeder_small_u128`, `rm_sequences_zigzag`, `rm_sequences_zigzag_u128`, `rm_sequences_zigzag_work_len`, `rm_sequences_bernoulli`, `rm_sequences_genocchi`, `rm_sequences_prime_count`, `rm_sequences_prime_count_work_len`.
