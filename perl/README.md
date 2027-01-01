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

## Wide sequences, factors and prime counting

`motzkin(n)`, `schroeder_large(n)`, `schroeder_small(n)` and `zigzag(n)`
return u128 decimal strings by default; pass `64` as the second argument for u64.
These are the Perl names of the corresponding C functions ending in `_u128`.
`bernoulli(n)` returns a fraction and `genocchi(n)` returns an exact integer.
Perl allocates the zigzag workspace internally, so no `zigzag_work_len` is exposed.

`prime_count(x)` counts primes at most the u64 integer x, using an internally
allocated quotient sieve. `prime_count_work_len(x)` reports its number of count
entries, `2*(floor(sqrt(x))+1)`. Memory grows with sqrt(x); time grows as x^(3/4).

`is_prime_u128(n)` returns `Composite`, `Prime` for a prime below 2^64, or
`ProbablePrime` for a larger number that passes Baillie-PSW. Probable primes
are not certified primes.
`factor_u128(n, max_steps)` returns a hash reference with `factors` (ascending
`[prime string, exponent]` pairs), `count`, and `rest` (the unsplit composite
part as a decimal string; 1 when complete). Its shared Brent search budget
excludes trial division, prime tests, square splitting and u64 factoring.
`radical(n)` returns the exact product of the distinct primes of positive u64 n.
`abc_quality(a,b,c)` returns the floating point logarithm ratio for positive,
coprime u64 a and b with a+b=c; the sum is checked for u64 overflow.
Invalid arguments throw `Error::InvalidInput` naming the argument.
