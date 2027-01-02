# Math::RiceMath::Sequences, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

## Install

Use Perl 5.20 or later. From the repository root, run directly from the checkout:

Install the released package from CPAN with:

```sh
cpanm Math::RiceMath::Sequences
```

See [Math::RiceMath::Sequences on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Sequences).
You can also use the source instructions below.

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

Tests require `Test2::V0`; runtime use requires only core modules. Run the test suite from a complete checkout. Add the installation's `lib/perl5` directory to
`PERL5LIB` when using that prefix. `make distcheck` and `make dist` check and
package the distribution without publishing it.

The pure-Perl module needs no compiler or native library. It uses only Perl core modules at runtime.
Use a platform with Perl 5.20 or later.

## Quick start

Run each complete program with `perl -Iperl/lib program.pl` from the checkout root.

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

```text
F(20) = 6765
C(10, 3) = 120
totient(12) = 4
primes = 2, 3, 5, 7, 11
binomial transform = 1, 2, 4, 8
prev_prime(2): NoValue
```

This program shows how to catch an error:

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences ();

my $success = eval { Math::RiceMath::Sequences::prev_prime(2); 1 };
my $error = $@;
if ( !$success && ref $error && $error->isa('Math::RiceMath::Sequences::Error::NoValue') ) {
    print $error->kind, q{: }, $error->reason, "\n";
}
```

```text
NoValue: no prime below n
```

## Functions

Each short example uses `use Math::RiceMath::Sequences ();`.
Run it with the checkout library path shown in the quick start.

All inputs and outputs have no physical unit. Counts, indices, terms and remainders are dimensionless.

- **Sequence:** a list of numbers in a fixed order, for example 1, 1, 2, 3, 5, 8.
- **Term:** one number in a sequence. The first term has index 0, unless the text says "indexed from 1".
- **Index:** the place of a term in the sequence.
- **Prime number:** a whole number above 1 that only 1 and itself divide with no remainder.
- **Divisor:** a number that divides another number with no remainder. The divisors of 6 are 1, 2, 3 and 6.
- **Factorial:** the product of all whole numbers from 1 up to n. It is written n!.
- **Binomial coefficient:** the number of ways to pick k things from n things when the order does not matter.
- **Partition:** a way to write a number as a sum of smaller whole numbers. The order does not matter.
- **Recurrence:** a rule that gives each term from the terms before it.
- **Modulus:** the number that you divide by to get a remainder. "Modulo p" means "the remainder after division by p".
- **Overflow:** the answer is too big for the number type. The library returns an error and not a wrong number.
- **Transform:** a rule that turns one sequence into another sequence.
- **Buffer:** a list that you give to the function. The function writes its answer into it.


| Name | What it does |
|---|---|
| [`fibonacci`](#fibonacci) | The Fibonacci number F(n). |
| [`lucas`](#lucas) | The Lucas number L(n). |
| [`fibonacci_into`](#fibonacci_into) | `out[i]` holds F(i) for each place i. |
| [`fibonacci_index`](#fibonacci_index) | The matching index when x is the Fibonacci number F(n), and no match otherwise. |
| [`binomial`](#binomial) | The binomial coefficient C(n, k). |
| [`catalan`](#catalan) | The Catalan number C(n). |
| [`bell`](#bell) | The Bell number B(n). |
| [`stirling2`](#stirling2) | The Stirling number of the second kind S(n, k). |
| [`stirling1`](#stirling1) | The unsigned Stirling number of the first kind c(n, k). |
| [`factorial`](#factorial) | n! |
| [`double_factorial`](#double_factorial) | n!! |
| [`subfactorial`](#subfactorial) | The subfactorial !n. |
| [`polygonal`](#polygonal) | The n-th s-gonal number. |
| [`pyramidal`](#pyramidal) | The s-gonal pyramidal number. |
| [`polygonal_index`](#polygonal_index) | The matching index when x is the n-th s-gonal number, and no match otherwise. |
| [`partitions_into`](#partitions_into) | `out[n]` holds p(n), the number of partitions of n. |
| [`distinct_partitions_into`](#distinct_partitions_into) | `out[n]` holds q(n), the number of partitions of n into different parts. |
| [`is_prime`](#is_prime) | A true or false scalar. The answer is exact for every u64. |
| [`next_prime`](#next_prime) | The smallest prime above n. |
| [`prev_prime`](#prev_prime) | The largest prime below n. |
| [`primes_into`](#primes_into) | `out[i]` holds the (i+1)-th prime, so `out[0]` is 2. |
| [`nth_prime`](#nth_prime) | The n-th prime. |
| [`totient`](#totient) | Euler's totient of n. |
| [`mobius`](#mobius) | The Moebius value: -1, 0 or 1. |
| [`divisor_count`](#divisor_count) | The number of divisors of n. |
| [`divisor_sigma`](#divisor_sigma) | The sum of d to the power k, over all divisors d of n. |
| [`omega`](#omega) | The number of different prime factors. |
| [`big_omega`](#big_omega) | The number of prime factors with repeats. |
| [`binomial_transform`](#binomial_transform) | `out` holds the transformed terms. |
| [`inverse_binomial_transform`](#inverse_binomial_transform) | `out` holds the original terms. |
| [`mobius_transform`](#mobius_transform) | `out` holds the transformed terms. |
| [`inverse_mobius_transform`](#inverse_mobius_transform) | `out` holds the summed terms. |
| [`euler_transform`](#euler_transform) | `out[0]` holds the first output term (index 1). |
| [`inverse_euler_transform`](#inverse_euler_transform) | `out[0]` holds the first recovered term (index 1). |
| [`berlekamp_massey`](#berlekamp_massey) | The length L of the rule. The first L places of `out` hold its coefficients. |
| [`guess_linear_recurrence`](#guess_linear_recurrence) | A matching order when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives no match when no such rule exists. |
| [`linear_recurrence_nth`](#linear_recurrence_nth) | The exact term a(n) as an `i128`. |
| [`linear_recurrence_nth_mod`](#linear_recurrence_nth_mod) | The term a(n) modulo `p`. |

The coefficient order is `a(i) = c(1)*a(i-1) + ... + c(L)*a(i-L)`.
Initial values start at index zero. Discovery returns order zero for an empty or zero list.
Berlekamp-Massey has a unique rule when `2*L <= N`. An integer guess must pass this length check and match all terms.
Keep input, output and scratch storage separate. A failed fill can leave partial output.
Transforms write only the input-length prefix. Unused output tails stay unchanged.
Binomial transforms start at index zero. Moebius and Euler transforms start at mathematical index one, stored at offset zero.
Euler integer division truncates toward zero.

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `Math::RiceMath::Sequences::fibonacci($n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index or count | 0 to 2^32 - 1 |

`n`: the index, a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The result uses u128 (up to n = 186).

**Result:** decimal string (u128): the exact unsigned term. Unit: none.
This is the Fibonacci number F(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::fibonacci(20), "\n";
```

```text
6765
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `Math::RiceMath::Sequences::lucas($n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index or count | 0 to 2^32 - 1 |

`n`: the index, a whole number from 0 up. L(0) is 2 and L(1) is 1. The result uses u128.

**Result:** decimal string (u128): the exact unsigned term. Unit: none.
This is the Lucas number L(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::lucas(10), "\n";
```

```text
123
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `Math::RiceMath::Sequences::fibonacci_into(\@out)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `array reference of u128 decimal strings` | none | output buffer | empty is allowed; length is the number of terms |

`out`: a buffer that you give. Its length is the number of terms. It can hold at most 187 terms.

**Result:** No scalar result. out holds the terms in order. Unit: none.
`out[i]` holds F(i) for each place i.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 5;
Math::RiceMath::Sequences::fibonacci_into( \@out );
print join( q{ }, @out ), "\n";
```

```text
0 1 1 2 3
```

**Method:** It adds the two previous terms along the buffer.

### `fibonacci_index`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `Math::RiceMath::Sequences::fibonacci_index($x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `u128 integer` | none | number to test | 0 to 2^128 - 1 |

`x`: any u128 value, 0 or more.

**Result:** integer or undef: the first matching index, or undef; one maps to index one. Unit: none.
The function returns the matching index when x is the Fibonacci number F(n), and no match otherwise.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.

**Example:**

```perl
print Math::RiceMath::Sequences::fibonacci_index(55), "\n";
```

```text
10
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `Math::RiceMath::Sequences::binomial($n, $k)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number of items | 0 to 2^64 - 1 |
| `k` | `u64 integer` | none | number to choose | 0 to 2^64 - 1; k > n gives zero |

`n`: the number of things, 0 to 2^64 - 1. `k`: the number to pick, 0 to 2^64 - 1. When k is more than n, the answer is 0.

**Result:** decimal string (u128): the number of choices. Unit: none.
This is the binomial coefficient C(n, k).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::binomial(12, 5), "\n";
```

```text
792
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `Math::RiceMath::Sequences::catalan($n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index or count | 0 to 2^32 - 1 |

`n`: a whole number from 0 up. Values above 1000 always overflow.

**Result:** decimal string (u128): the exact unsigned term. Unit: none.
This is the Catalan number C(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::catalan(5), "\n";
```

```text
42
```

**Method:** It builds each term from the term before it with an exact division.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `Math::RiceMath::Sequences::bell($n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index or count | 0 to 2^32 - 1 |

`n`: the size of the set, a whole number. Values of 64 or more always overflow.

**Result:** decimal string (u128): the exact unsigned term. Unit: none.
This is the Bell number B(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::bell(5), "\n";
```

```text
52
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `Math::RiceMath::Sequences::stirling2($n, $k)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | number of items | 0 to 65535 |
| `k` | `u32 integer` | none | number of groups or cycles | 0 to 2^32 - 1; k > n gives zero |

`n`: the number of things, 0 to 65535. `k`: the number of groups, a whole number. When k is more than n, the answer is 0.

**Result:** decimal string (u128): the exact count. Unit: none.
This is the Stirling number of the second kind S(n, k).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is above 65535. Use n <= 65535. A scalar outside its stated integer range also gives this error. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::stirling2(6, 3), "\n";
```

```text
90
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `Math::RiceMath::Sequences::stirling1($n, $k)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | number of items | 0 to 65535 |
| `k` | `u32 integer` | none | number of groups or cycles | 0 to 2^32 - 1; k > n gives zero |

`n`: the number of things, 0 to 65535. `k`: the number of cycles, a whole number. When k is more than n, the answer is 0.

**Result:** decimal string (u128): the exact count. Unit: none.
This is the unsigned Stirling number of the first kind c(n, k).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is above 65535. Use n <= 65535. A scalar outside its stated integer range also gives this error. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::stirling1(6, 3), "\n";
```

```text
225
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `Math::RiceMath::Sequences::factorial($n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index or count | 0 to 2^32 - 1 |

`n`: a whole number from 0 up. 0! is 1. The last fit is 34! for u128.

**Result:** decimal string (u128): the exact unsigned term. Unit: none.
n!

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::factorial(10), "\n";
```

```text
3628800
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `Math::RiceMath::Sequences::double_factorial($n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index or count | 0 to 2^32 - 1 |

`n`: a whole number from 0 up. 0!! is 1.

**Result:** decimal string (u128): the exact unsigned term. Unit: none.
n!!

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::double_factorial(9), "\n";
```

```text
945
```

**Method:** It multiplies every second number with checked arithmetic.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `Math::RiceMath::Sequences::subfactorial($n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index or count | 0 to 2^32 - 1 |

`n`: a whole number from 0 to 2^32 - 1.

**Result:** decimal string (u128): the exact unsigned term. Unit: none.
This is the subfactorial !n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::subfactorial(6), "\n";
```

```text
265
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `Math::RiceMath::Sequences::polygonal($s, $n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `u32 integer` | none | number of sides | 3 to 2^32 - 1 |
| `n` | `u64 integer` | none | index or layer count | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 2^32 - 1. `n`: the index, 0 to 2^64 - 1.

**Result:** decimal string (u128): the exact dot count. Unit: none.
This is the n-th s-gonal number.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: s is below 3. Use at least three sides. A scalar outside its stated integer range also gives this error. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::polygonal(4, 5), "\n";
```

```text
25
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `Math::RiceMath::Sequences::pyramidal($s, $n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `u32 integer` | none | number of sides | 3 to 2^32 - 1 |
| `n` | `u64 integer` | none | index or layer count | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 2^32 - 1. `n`: the number of layers, 0 to 2^64 - 1. Zero layers give 0.

**Result:** decimal string (u128): the exact dot count. Unit: none.
This is the s-gonal pyramidal number.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: s is below 3. Use at least three sides. A scalar outside its stated integer range also gives this error. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::pyramidal(4, 5), "\n";
```

```text
55
```

**Method:** It sums the polygon layers with an exact formula.

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `Math::RiceMath::Sequences::polygonal_index($s, $x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `u32 integer` | none | number of sides | 3 to 2^32 - 1 |
| `x` | `u64 integer` | none | number to test | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 2^32 - 1. `x`: the number to test, 0 to 2^64 - 1.

**Result:** decimal index string or undef: the matching index, or undef; zero maps to zero. Unit: none.
The function returns the matching index when x is the n-th s-gonal number, and no match otherwise.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: s is below 3. Use at least three sides. A scalar outside its stated integer range also gives this error. Use an exact integer in range.

**Example:**

```perl
print Math::RiceMath::Sequences::polygonal_index(4, 25), "\n";
```

```text
5
```

**Method:** It solves the polygon formula for n and checks the answer.

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `Math::RiceMath::Sequences::partitions_into(\@out)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `array reference of u128 decimal strings` | none | output buffer | empty is allowed; length is the number of terms |

`out`: a buffer that you give. Its length is the number of terms, so the largest n is length minus 1. At most 1459 terms fit u128.

**Result:** No scalar result. out holds the terms in order. Unit: none.
`out[n]` holds p(n), the number of partitions of n.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 5;
Math::RiceMath::Sequences::partitions_into( \@out );
print join( q{ }, @out ), "\n";
```

```text
1 1 2 3 5
```

**Method:** It adds each part size in turn, with exact sums.

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `Math::RiceMath::Sequences::distinct_partitions_into(\@out)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `array reference of u128 decimal strings` | none | output buffer | empty is allowed; length is the number of terms |

`out`: a buffer that you give. Its length is the number of terms. At most 2822 terms fit u128.

**Result:** No scalar result. out holds the terms in order. Unit: none.
`out[n]` holds q(n), the number of partitions of n into different parts.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 5;
Math::RiceMath::Sequences::distinct_partitions_into( \@out );
print join( q{ }, @out ), "\n";
```

```text
1 1 1 2 2
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `Math::RiceMath::Sequences::is_prime($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number to test | 0 to 2^64 - 1 |

`n`: any u64 value. Numbers below 2 are not prime.

**Result:** boolean scalar: true for a prime, false otherwise. Unit: none.
A true or false scalar. The answer is exact for every u64.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.

**Example:**

```perl
print Math::RiceMath::Sequences::is_prime(97), "\n";
```

```text
1
```

**Method:** It uses a fixed test that is correct for every `u64`.

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `Math::RiceMath::Sequences::next_prime($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number to test | 0 to 2^64 - 1 |

`n`: any u64 value. The answer is above n, also when n is prime.

**Result:** decimal string (u64): the strict neighboring prime. Unit: none.
This is the smallest prime above n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: No larger prime fits u64. Use n below 18446744073709551557.

**Example:**

```perl
print Math::RiceMath::Sequences::next_prime(100), "\n";
```

```text
101
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `Math::RiceMath::Sequences::prev_prime($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number to test | 0 to 2^64 - 1 |

`n`: a u64 value of at least 3.

**Result:** decimal string (u64): the strict neighboring prime. Unit: none.
This is the largest prime below n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: A scalar argument is not an integer in its stated range. Supply an exact integer in range.
- `Math::RiceMath::Sequences::Error::NoValue`: n is 2 or less. Use n >= 3 to get a prime below n.

**Example:**

```perl
print Math::RiceMath::Sequences::prev_prime(100), "\n";
```

```text
97
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `Math::RiceMath::Sequences::primes_into(\@out)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `array reference of u64 integers` | none | output buffer | empty is allowed; length is the number of terms |

`out`: a buffer that you give. Its length is the number of primes, not a limit on their size.

**Result:** No scalar result. out holds the terms in order. Unit: none.
`out[i]` holds the (i+1)-th prime, so `out[0]` is 2.

**Errors:** No errors for inputs of the stated types.

**Example:**

```perl
my @out = (0) x 5;
Math::RiceMath::Sequences::primes_into( \@out );
print join( q{ }, @out ), "\n";
```

```text
2 3 5 7 11
```

**Method:** It walks the primes in order with a prime test.

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `Math::RiceMath::Sequences::nth_prime($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | prime index, starting at one | 1 to 2^32 - 1 |

`n`: the place, 1 to 2^32 - 1.

**Result:** decimal string (u64): the prime at index n. Unit: none.
This is the n-th prime.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is zero. Use a one-based index of at least 1. A scalar outside its stated integer range also gives this error. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::nth_prime(10), "\n";
```

```text
29
```

**Method:** It walks the primes in order and counts them.

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `Math::RiceMath::Sequences::totient($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1. totient(1) is 1.

**Result:** decimal string (u64): the count. Unit: none.
Euler's totient of n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is zero. Use a positive integer n. A scalar outside its stated integer range also gives this error. Use an exact integer in range.

**Example:**

```perl
print Math::RiceMath::Sequences::totient(12), "\n";
```

```text
4
```

**Method:** It splits n into prime factors and applies the product formula.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `Math::RiceMath::Sequences::mobius($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** integer: the Moebius value, -1, 0, or 1. Unit: none.
This is the Moebius value: -1, 0 or 1.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is zero. Use a positive integer n. A scalar outside its stated integer range also gives this error. Use an exact integer in range.

**Example:**

```perl
print Math::RiceMath::Sequences::mobius(12), "\n";
```

```text
0
```

**Method:** It splits n into prime factors and looks at their powers.

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `Math::RiceMath::Sequences::divisor_count($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** decimal string (u64): the count. Unit: none.
This is the number of divisors of n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is zero. Use a positive integer n. A scalar outside its stated integer range also gives this error. Use an exact integer in range.

**Example:**

```perl
print Math::RiceMath::Sequences::divisor_count(12), "\n";
```

```text
6
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `Math::RiceMath::Sequences::divisor_sigma($k, $n)`.
The unsigned result uses the u128 range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `u32 integer` | none | power of each divisor | 0 to 2^32 - 1 |
| `n` | `u64 integer` | none | number to factor | 1 to 2^64 - 1 |

`k`: the power, 0 to 2^32 - 1. `n`: 1 to 2^64 - 1.

**Result:** decimal string (u128): the sum of divisor powers. Unit: none.
This is the sum of d to the power k, over all divisors d of n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is zero. Use a positive integer n. A scalar outside its stated integer range also gives this error. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
print Math::RiceMath::Sequences::divisor_sigma(1, 12), "\n";
```

```text
28
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `Math::RiceMath::Sequences::omega($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** integer: the prime-factor count. Unit: none.
This is the number of different prime factors.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is zero. Use a positive integer n. A scalar outside its stated integer range also gives this error. Use an exact integer in range.

**Example:**

```perl
print Math::RiceMath::Sequences::omega(12), "\n";
```

```text
2
```

**Method:** It splits n into prime factors and counts them once each.

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `Math::RiceMath::Sequences::big_omega($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64 integer` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** integer: the prime-factor count. Unit: none.
This is the number of prime factors with repeats.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: n is zero. Use a positive integer n. A scalar outside its stated integer range also gives this error. Use an exact integer in range.

**Example:**

```perl
print Math::RiceMath::Sequences::big_omega(12), "\n";
```

```text
3
```

**Method:** It splits n into prime factors and adds the powers.

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `Math::RiceMath::Sequences::binomial_transform(\@a, \@out)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `array reference of i128 integers` | none | input terms; N is their count | each term is i128; N <= 128 |
| `out` | `array reference of i128 integers` | none | output terms | length >= N |

`a`: the input terms, at most 128 whole numbers (i128). `out`: a buffer that is at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
`out` holds the transformed terms.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: a has more than 128 terms, or out is too short. Use at most 128 terms and an output buffer of length N.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 4;
Math::RiceMath::Sequences::binomial_transform( [ 1, 1, 1, 1 ], \@out );
print join( q{ }, @out ), "\n";
```

```text
1 2 4 8
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `Math::RiceMath::Sequences::inverse_binomial_transform(\@a, \@out)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `array reference of i128 integers` | none | input terms; N is their count | each term is i128; N <= 128 |
| `out` | `array reference of i128 integers` | none | output terms | length >= N |

`a`: the input terms, at most 128 whole numbers (i128). `out`: a buffer that is at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
`out` holds the original terms.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: a has more than 128 terms, or out is too short. Use at most 128 terms and an output buffer of length N.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 4;
Math::RiceMath::Sequences::inverse_binomial_transform( [ 1, 2, 4, 8 ], \@out );
print join( q{ }, @out ), "\n";
```

```text
1 1 1 1
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `Math::RiceMath::Sequences::mobius_transform(\@a, \@out)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `array reference of i128 integers` | none | input terms; N is their count | each term is i128 |
| `out` | `array reference of i128 integers` | none | output terms | length >= N |

`a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer that is at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
`out` holds the transformed terms.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: out is too short. Give it at least N entries.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 4;
Math::RiceMath::Sequences::mobius_transform( [ 1, 1, 1, 1 ], \@out );
print join( q{ }, @out ), "\n";
```

```text
1 0 0 0
```

**Method:** It sums each term with the Moebius value of the quotient.

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `Math::RiceMath::Sequences::inverse_mobius_transform(\@a, \@out)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `array reference of i128 integers` | none | input terms; N is their count | each term is i128 |
| `out` | `array reference of i128 integers` | none | output terms | length >= N |

`a`: the input terms, indexed from 1. `out`: a buffer that is at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
`out` holds the summed terms.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: out is too short. Give it at least N entries.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 4;
Math::RiceMath::Sequences::inverse_mobius_transform( [ 1, 1, 1, 1 ], \@out );
print join( q{ }, @out ), "\n";
```

```text
1 2 2 3
```

**Method:** It adds the terms at every divisor of each place.

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `Math::RiceMath::Sequences::euler_transform(\@a, \@out, \@work)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `array reference of i128 integers` | none | input terms; N is their count | each term is i128 |
| `out` | `array reference of i128 integers` | none | output terms | length >= N |
| `work` | `array reference of i128 integers` | none | scratch buffer | length >= N |

`a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer at least as long as `a`. `work`: a scratch buffer at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
`out[0]` holds the first output term (index 1).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: out or work is too short. Give each at least N entries.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 4;
my @work = (0) x 4;
Math::RiceMath::Sequences::euler_transform( [ 1, 1, 1, 1 ], \@out, \@work );
print join( q{ }, @out ), "\n";
```

```text
1 2 3 5
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `Math::RiceMath::Sequences::inverse_euler_transform(\@b, \@out, \@work)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `array reference of i128 integers` | none | input terms; N is their count | each term is i128 |
| `out` | `array reference of i128 integers` | none | output terms | length >= N |
| `work` | `array reference of i128 integers` | none | scratch buffer | length >= N |

`b`: the input terms, indexed from 1. `out`: a buffer at least as long as `b`. `work`: a scratch buffer at least as long as `b`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
`out[0]` holds the first recovered term (index 1).

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: out or work is too short. Give each at least N entries.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @out = (0) x 4;
my @work = (0) x 4;
Math::RiceMath::Sequences::inverse_euler_transform( [ 1, 2, 3, 5 ], \@out, \@work );
print join( q{ }, @out ), "\n";
```

```text
1 1 1 1
```

**Method:** It solves for each term in turn with exact arithmetic.

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `Math::RiceMath::Sequences::berlekamp_massey(\@seq, $p, \@out, \@work)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `array reference of u64 integers` | none | input terms; N is their count | each term < p |
| `p` | `u64 integer` | none | prime modulus | prime, 2 to 2^64 - 1 |
| `out` | `array reference of u64 integers` | none | output coefficients | length >= N |
| `work` | `array reference of u64 integers` | none | scratch buffer | length >= 2*N + 2 |

`seq`: the terms, each from 0 up to below `p`. `p`: a prime from 2 to 2^64 - 1. `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 2 times the length of `seq`, plus 2.

**Result:** integer: order L; out holds L coefficients, each below p. Unit: none.
This is the length L of the rule. The first L places of `out` hold its coefficients.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: p is not prime, a term is outside 0 through p-1, or a buffer is too short. Use a prime p, terms below p, out length >= N, and work length >= 2*N+2.

**Example:**

```perl
my @seq = ( 0, 1, 1, 2, 3, 5 );
my @out = (0) x 6;
my @work = (0) x 14;
my $order = Math::RiceMath::Sequences::berlekamp_massey( \@seq, 101, \@out, \@work );
print $order, q{ }, join( q{ }, @out[ 0 .. $order - 1 ] ), "\n";
```

```text
2 1 1
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `Math::RiceMath::Sequences::guess_linear_recurrence(\@seq, \@out, \@work)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `array reference of i128 integers` | none | input terms; N is their count | each term is i128 |
| `out` | `array reference of i128 integers` | none | output coefficients | length >= N |
| `work` | `array reference of u64 integers` | none | scratch buffer | length >= 5*N + 2 |

`seq`: the terms (i128). `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 5 times the length of `seq`, plus 2.

**Result:** integer or undef: order L, or undef when no rule passes the check; out holds L signed i128 coefficients. Unit: none.
The function returns an order when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives no match when no such rule exists.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: out or work is too short. Use out length >= N and work length >= 5*N+2. Keep every input term in the i128 range.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @seq = ( 0, 1, 1, 2, 3, 5 );
my @out = (0) x 6;
my @work = (0) x 32;
my $order = Math::RiceMath::Sequences::guess_linear_recurrence( \@seq, \@out, \@work );
print $order, q{ }, join( q{ }, @out[ 0 .. $order - 1 ] ), "\n";
```

```text
2 1 1
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `Math::RiceMath::Sequences::linear_recurrence_nth(\@coeffs, \@init, $n, \@work)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `array reference of i128 integers` | none | coefficients; L is their count | L >= 1; each term is i128 |
| `init` | `array reference of i128 integers` | none | first L terms, starting at index zero | length = L; each term is i128 |
| `n` | `u64 integer` | none | term index, starting at zero | 0 to 2^64 - 1; takes n steps |
| `work` | `array reference of i128 integers` | none | scratch buffer | length >= L |

`coeffs`: the coefficients, at least 1, with the one for the previous term first. `init`: the first terms, as many as `coeffs`. `n`: the index, from 0. `work`: a scratch buffer at least as long as `coeffs`. It takes n steps, so a very large n is slow.

**Result:** signed decimal string (i128): the signed i128 term at index n. Unit: none.
This is the exact term a(n) as an i128.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: coeffs is empty, init has a different length, or work is too short. Use L >= 1, init length L, and work length >= L.
- `Math::RiceMath::Sequences::Error::Overflow`: The result or a checked product or partial sum is outside its integer range. Use smaller input values.

**Example:**

```perl
my @work = (0) x 2;
print Math::RiceMath::Sequences::linear_recurrence_nth( [ 1, 1 ], [ 0, 1 ], 20, \@work ), "\n";
```

```text
6765
```

**Method:** It runs the rule n times with checked arithmetic.

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `Math::RiceMath::Sequences::linear_recurrence_nth_mod(\@coeffs, \@init, $n, $p, \@work)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `array reference of u64 integers` | none | coefficients; L is their count | L >= 1; each term < p |
| `init` | `array reference of u64 integers` | none | first L terms, starting at index zero | length = L; each term < p |
| `n` | `u64 integer` | none | term index, starting at zero | 0 to 2^64 - 1 |
| `p` | `u64 integer` | none | modulus; may be composite | 2 to 2^64 - 1 |
| `work` | `array reference of u64 integers` | none | scratch buffer | length >= 4*L |

`coeffs`: the coefficients, each below `p`. `init`: the first terms, each below `p`, as many as `coeffs`. `n`: the index, from 0. `p`: the modulus, 2 or more. `work`: a scratch buffer of at least 4 times the length of `coeffs`.

**Result:** decimal string (u64): the term modulo p, from zero to p-1. Unit: none.
This is the term a(n) modulo `p`.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: p is below 2, coeffs is empty, a coefficient or initial value is outside 0 through p-1, init has a different length, or work is too short. Use p >= 2, L >= 1, residues below p, init length L, and work length >= 4*L.

**Example:**

```perl
my @work = (0) x 8;
print Math::RiceMath::Sequences::linear_recurrence_nth_mod( [ 1, 1 ], [ 0, 1 ], 20, 101, \@work ), "\n";
```

```text
99
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

### `motzkin`

**In plain words:** Tells you the n-th Motzkin number. It counts the ways to draw non-crossing chords between n points on a circle. Use it to count such structures.

**Call:** `Math::RiceMath::Sequences::motzkin($n, $bits)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index of the number | 0 to 2^32 - 1 |
| `bits` | `integer` | none | optional width of the result, 64 or 128 (default 128) | 64 or 128 |

**Result:** decimal string (u128, or u64 with `bits` 64): the exact number. Unit: none.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: `n` or `bits` is outside its range. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: the exact result does not fit the output type. Use the default width of 128 bits, or a smaller index.

**Example:**

```perl
print Math::RiceMath::Sequences::motzkin(10), "\n";
```

```text
2188
```

**Method:** It adds the products of binomial coefficients and Catalan numbers, with exact integers.

### `schroeder_large`

**In plain words:** Tells you the n-th large Schroeder number. It counts lattice paths with diagonal steps that stay on one side of the diagonal. Use it to count such structures.

**Call:** `Math::RiceMath::Sequences::schroeder_large($n, $bits)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index of the number | 0 to 2^32 - 1 |
| `bits` | `integer` | none | optional width of the result, 64 or 128 (default 128) | 64 or 128 |

**Result:** decimal string (u128, or u64 with `bits` 64): the exact number. Unit: none.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: `n` or `bits` is outside its range. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: the exact result does not fit the output type. Use the default width of 128 bits, or a smaller index.

**Example:**

```perl
print Math::RiceMath::Sequences::schroeder_large(4), "\n";
```

```text
90
```

**Method:** It adds the products of binomial coefficients and Catalan numbers, with exact integers.

### `schroeder_small`

**In plain words:** Tells you the n-th small Schroeder number. It is half of the large one for n above 0. Use it to count such structures.

**Call:** `Math::RiceMath::Sequences::schroeder_small($n, $bits)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index of the number | 0 to 2^32 - 1 |
| `bits` | `integer` | none | optional width of the result, 64 or 128 (default 128) | 64 or 128 |

**Result:** decimal string (u128, or u64 with `bits` 64): the exact number. Unit: none.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: `n` or `bits` is outside its range. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: the exact result does not fit the output type. Use the default width of 128 bits, or a smaller index.

**Example:**

```perl
print Math::RiceMath::Sequences::schroeder_small(4), "\n";
```

```text
45
```

**Method:** It halves the exact large Schroeder number.

### `zigzag`

**In plain words:** Tells you the n-th zigzag (Euler up/down) number. It counts the alternating permutations of n items. Use it to count such structures.

**Call:** `Math::RiceMath::Sequences::zigzag($n, $bits)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index of the number | 0 to 2^32 - 1 |
| `bits` | `integer` | none | optional width of the result, 64 or 128 (default 128) | 64 or 128 |

**Result:** decimal string (u128, or u64 with `bits` 64): the exact number. Unit: none.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: `n` or `bits` is outside its range. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: the exact result does not fit the output type. Use the default width of 128 bits, or a smaller index.

**Example:**

```perl
print Math::RiceMath::Sequences::zigzag(9), "\n";
```

```text
7936
```

**Method:** It builds the Seidel triangle row by row. Each partial sum must fit in 128 bits.

### `bernoulli`

**In plain words:** Tells you the n-th Bernoulli number as a fraction, text `numerator/denominator`. Use it to count such structures.

**Call:** `Math::RiceMath::Sequences::bernoulli($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index of the number | 0 to 2^32 - 1 |

**Result:** text `numerator/denominator`: the exact fraction. Unit: none.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: `n` or `bits` is outside its range. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: the exact result does not fit the output type. Bernoulli and Genocchi numbers are exact up to n = 38 and for odd n.

**Example:**

```perl
print Math::RiceMath::Sequences::bernoulli(16), "\n";
```

```text
-3617/510
```

**Method:** It takes the zigzag number of n - 1, multiplies it by n, divides by 2^n (2^n - 1) and reduces the fraction.

### `genocchi`

**In plain words:** Tells you the n-th Genocchi number. It is a whole number that can be negative. Use it to count such structures.

**Call:** `Math::RiceMath::Sequences::genocchi($n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32 integer` | none | index of the number | 0 to 2^32 - 1 |

**Result:** decimal string (i128): the exact signed number. Unit: none.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput`: `n` or `bits` is outside its range. Use an exact integer in range.
- `Math::RiceMath::Sequences::Error::Overflow`: the exact result does not fit the output type. Bernoulli and Genocchi numbers are exact up to n = 38 and for odd n.

**Example:**

```perl
print Math::RiceMath::Sequences::genocchi(10), "\n";
```

```text
-155
```

**Method:** It takes the zigzag number of n - 1, multiplies it by n and shifts it right by n - 1 bits.

### `is_prime_u128`

**In plain words:** Classifies a u128 integer as composite, prime or probable prime.

**Call:** `Math::RiceMath::Sequences::is_prime_u128(n)`.

**Inputs:** n is an unsigned integer below 2^128.

**Result:** Composite, Prime below 2^64, or ProbablePrime above that range; the latter is not a proof.

**Errors:** InvalidInput names n outside the u128 range.

**Example:**

```perl
print Math::RiceMath::Sequences::is_prime_u128(97), "\n";
```

```text
Prime
```

**Method:** Baillie-PSW: small divisors, square rejection, strong base-2 and Selfridge Lucas tests; the u64 test is deterministic.

### `factor_u128`

**In plain words:** Finds prime factors within a fixed search budget.

**Call:** `Math::RiceMath::Sequences::factor_u128(n, max_steps)`.

**Inputs:** n is positive u128; max_steps is a u64 count.

**Result:** A hash reference with factors (ascending [prime string, exponent] pairs), count, and rest (the unsplit composite part, 1 when complete). Wide factors are probable primes.

**Errors:** InvalidInput names n or max_steps when outside its domain.

**Example:**

```perl
print Math::RiceMath::Sequences::factor_u128(360, 1000)->{count}, "\n";
```

```text
3
```

**Method:** Small-prime division, u64 factorization, square splitting and bounded Brent search. Trial division, prime tests, squares and u64 factoring do not consume the shared budget.

### `radical`

**In plain words:** Multiplies the distinct primes of a positive number.

**Call:** `Math::RiceMath::Sequences::radical(n)`.

**Inputs:** n is a positive u64 integer.

**Result:** An exact decimal string containing the product of distinct primes.

**Errors:** InvalidInput names n when it is not a positive u64.

**Example:**

```perl
print Math::RiceMath::Sequences::radical(735134400), "\n";
```

```text
510510
```

**Method:** Factor n, then multiply each distinct prime once.

### `abc_quality`

**In plain words:** Measures the logarithm ratio of a coprime abc triple.

**Call:** `Math::RiceMath::Sequences::abc_quality(a, b, c)`.

**Inputs:** a and b are positive u64 integers, c is u64, a+b=c, and gcd(a,b)=1.

**Result:** A floating point number: log(c)/(log(rad(a))+log(rad(b))+log(rad(c))).

**Errors:** InvalidInput names a, b or c for an invalid argument or triple; Overflow if a+b exceeds u64.

**Example:**

```perl
printf "%.6f\n", Math::RiceMath::Sequences::abc_quality(1, 8, 9);
```

```text
1.226294
```

**Method:** Compute the three radicals and their natural logarithms.

### `prime_count`

**In plain words:** Counts primes at most x.

**Call:** `Math::RiceMath::Sequences::prime_count(x)`.

**Inputs:** x is a u64 integer. Workspace grows with sqrt(x); choose x to fit available memory and time.

**Result:** An exact decimal string containing the number of primes at most x.

**Errors:** InvalidInput names x when it is outside u64.

**Example:**

```perl
print Math::RiceMath::Sequences::prime_count(1234567), "\n";
```

```text
95360
```

**Method:** A quotient sieve subtracts prime contributions from counts at floor(x/i); Perl allocates its own work.

### `prime_count_work_len`

**In plain words:** Reports the number of quotient-sieve count entries.

**Call:** `Math::RiceMath::Sequences::prime_count_work_len(x)`.

**Inputs:** x is a u64 integer.

**Result:** An exact decimal string: 2*(floor(sqrt(x))+1). The Perl count function manages its own memory.

**Errors:** InvalidInput names x when it is outside u64.

**Example:**

```perl
print Math::RiceMath::Sequences::prime_count_work_len(1234567), "\n";
```

```text
2224
```

**Method:** Exact integer square root followed by addition and doubling.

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
recurrence guess is `undef`, a successful absence.

## Number types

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

The public sequence functions return decimal strings for large exact integers.
Use `Math::BigInt` for later arithmetic. They do not return an unbounded result.

`abc_quality` returns a floating point logarithm ratio. Other numeric results
are integers or exact fractions. No precision variants are exposed.

## Accuracy

Integer and fraction results are exact and are compared for equality.
`abc_quality` uses native floating point logarithms; its replay tests allow
a relative rounding error of 1e-14. A `ProbablePrime` classification above
2^64 reports a passed Baillie-PSW test, not a proof of primality.
The tests compare integer results for equality with values computed from the definitions.
Independent exact calculations and sympy supply reference values where available.
The tests also check identities, inverse pairs, membership and boundary errors.
Products and partial sums have range checks. An intermediate step can overflow before
cancellation, even when the final mathematical result would fit.

The u64 factor list is also available from
`Math::RiceMath::Sequences::Arithmetic::factor(n)`. The main package exposes
`factor_u128(n, max_steps)` for both u64 and u128 inputs.

## Release notes

### Unreleased

The language pages now give plain words for each function.
Version 0.1.2 is on CPAN: install it with `cpanm Math::RiceMath::Sequences`. The checkout also supplies module version 0.1.2.
See the [full release notes](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sequences/issues).

## Technical notes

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

`perl/t/20-docs.t` extracts all 40 examples and compares their actual output with the page.
It also checks every exported function has a complete section. Output mismatches name the combined output line.
`perl/t/21-dist.t` copies distribution files to a temporary directory outside
the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`, and
checks the resulting tarball contents. It skips with a reason if make is absent.
Temporary build artifacts are cleaned without writing into the checkout.
The gate finishes with `GATE GREEN` on success.

The module uses core `Math::BigInt` for exact intermediate arithmetic.
It follows the Rust integer domains and checked overflow steps.
It needs no Rust library, FFI or runtime dependency outside the Perl core.
All 38 public functions are available.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
