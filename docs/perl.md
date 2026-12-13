# Math::RiceMath::Sequences, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

Example: `binomial(12, 5)` gives 792. This is the number of ways to pick 5 players from 12.

**Words to know**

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

This page is for the Perl module `Math::RiceMath::Sequences`. The module has 38 functions. It is pure Perl: it needs no compiler and no module outside the Perl core.

## Install

Use Perl 5.20 or newer, on any system that has Perl (Linux, macOS, Windows). The module is not on CPAN and in no other package registry. Use it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences
perl -Iperl/lib perl/examples/example.pl
```

To install it in a folder that you choose, run these commands in the `perl` folder. The tests need `Test2::V0`. The module itself needs only core modules.

```sh
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make test
make install
```

Then add `$HOME/perl5/lib/perl5` to the `PERL5LIB` variable. Import only the functions that you need. The module exports nothing by default:

```perl
use Math::RiceMath::Sequences qw(fibonacci);
```

## Quick start

A program that gets a result:

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(binomial);

print 'ways to pick 5 of 12: ', binomial( 12, 5 ), "\n";
```

```text
ways to pick 5 of 12: 792
```

A program that shows an error. The call `prev_prime(2)` throws an exception, because no prime exists below 2:

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(prev_prime);

my $success = eval { prev_prime(2); 1 };
my $error   = $@;
if ( !$success && ref $error ) {
    print 'class:   ', ref $error, "\n";
    print 'kind:    ', $error->kind, "\n";
    print 'reason:  ', $error->reason, "\n";
    print 'message: ', $error, "\n";
}
```

```text
class:   Math::RiceMath::Sequences::Error::NoValue
kind:    NoValue
reason:  no prime below n
message: no value: no prime below n
```

The complete example script `perl/examples/example.pl` uses several functions:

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

## Functions

Each name in the table links to its section.

| Function | What it does |
|---|---|
| [`fibonacci`](#fibonacci) | Tells you the n-th Fibonacci number. |
| [`lucas`](#lucas) | Tells you the n-th Lucas number. |
| [`fibonacci_into`](#fibonacci_into) | Fills a list with the first Fibonacci numbers. |
| [`fibonacci_index`](#fibonacci_index) | Tells you if a number is a Fibonacci number, and which one. |
| [`binomial`](#binomial) | Tells you how many ways exist to pick k things from n things when the order does not matter. |
| [`catalan`](#catalan) | Tells you the n-th Catalan number. |
| [`bell`](#bell) | Tells you how many ways exist to split a set of n things into groups. |
| [`stirling2`](#stirling2) | Tells you how many ways exist to split n things into exactly k non-empty groups. |
| [`stirling1`](#stirling1) | Tells you how many ways exist to seat n people at k round tables. |
| [`factorial`](#factorial) | Tells you the product of all whole numbers from 1 up to n. |
| [`double_factorial`](#double_factorial) | Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. |
| [`subfactorial`](#subfactorial) | Tells you how many ways exist to put n things in a new order so that none stays in its old place. |
| [`polygonal`](#polygonal) | Tells you the n-th number of a polygon family. |
| [`pyramidal`](#pyramidal) | Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. |
| [`polygonal_index`](#polygonal_index) | Tells you if a number is a polygon number for a given number of sides, and which one. |
| [`partitions_into`](#partitions_into) | Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. |
| [`distinct_partitions_into`](#distinct_partitions_into) | Fills a list with the number of ways to write each whole number as a sum of different whole numbers. |
| [`is_prime`](#is_prime) | Tells you if a number is prime. |
| [`next_prime`](#next_prime) | Tells you the first prime above a number. |
| [`prev_prime`](#prev_prime) | Tells you the last prime below a number. |
| [`primes_into`](#primes_into) | Fills a list with the first primes in order. |
| [`nth_prime`](#nth_prime) | Tells you the n-th prime. |
| [`totient`](#totient) | Tells you how many numbers from 1 to n share no factor with n. |
| [`mobius`](#mobius) | Tells you 0 if a square divides n. |
| [`divisor_count`](#divisor_count) | Tells you how many numbers divide n with no remainder. |
| [`omega`](#omega) | Tells you how many different primes divide n. |
| [`big_omega`](#big_omega) | Tells you how many prime factors n has when you count repeats. |
| [`divisor_sigma`](#divisor_sigma) | Tells you the sum of the k-th powers of all divisors of n. |
| [`binomial_transform`](#binomial_transform) | Turns one list of numbers into another with binomial weights. |
| [`inverse_binomial_transform`](#inverse_binomial_transform) | Undoes the binomial transform. |
| [`mobius_transform`](#mobius_transform) | Turns a list into a new list by a signed sum over the divisors of each place. |
| [`inverse_mobius_transform`](#inverse_mobius_transform) | Turns a list into a new list by adding the terms at the divisors of each place. |
| [`euler_transform`](#euler_transform) | Turns a list of counts into the list of counts of the whole. |
| [`inverse_euler_transform`](#inverse_euler_transform) | Undoes the Euler transform. |
| [`berlekamp_massey`](#berlekamp_massey) | Finds the shortest rule that makes a list of remainders. |
| [`guess_linear_recurrence`](#guess_linear_recurrence) | Guesses a rule with whole-number coefficients that makes a list of whole numbers. |
| [`linear_recurrence_nth`](#linear_recurrence_nth) | Tells you the n-th term of a sequence that follows a rule on its earlier terms. |
| [`linear_recurrence_nth_mod`](#linear_recurrence_nth_mod) | Tells you the remainder of the n-th term of a sequence that follows a rule. |

Each section below shows the Perl call, the inputs, the result, the errors, an example and the method. Names that start with `@` are arrays. You pass them as references, for example `\@out`. Make the output and scratch arrays before the call, for example `my @out = (0) x 5;`.

**Fibonacci and Lucas numbers**

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `Math::RiceMath::Sequences::fibonacci($n)` (import it with `use Math::RiceMath::Sequences qw(fibonacci);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (index) | Index of the term. F(0) is 0 and F(1) is 1. | 0 up. Fits `U64` up to 93 and `U128` up to 186. |

**Result:** A decimal string. Unit: none. F(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(fibonacci);

print fibonacci(10), "\n";
```

```text
55
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `Math::RiceMath::Sequences::lucas($n)` (import it with `use Math::RiceMath::Sequences qw(lucas);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (index) | Index of the term. L(0) is 2 and L(1) is 1. | 0 up. |

**Result:** A decimal string. Unit: none. L(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(lucas);

print lucas(10), "\n";
```

```text
123
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `Math::RiceMath::Sequences::fibonacci_into(\@out)` (import it with `use Math::RiceMath::Sequences qw(fibonacci_into);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@out` | `array reference` | none (count) | Buffer that you give. Its length is the number of terms. | At most 94 terms for `U64`, 187 for `U128`. May be empty. |

**Result:** No value. On success `@out` holds F(i) as decimal strings.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(fibonacci_into);

my @out = (0) x 8;
fibonacci_into( \@out );
print "@out\n";
```

```text
0 1 1 2 3 5 8 13
```

**Method:** It adds the two previous terms along the buffer.

### `fibonacci_index`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `Math::RiceMath::Sequences::fibonacci_index($x)` (import it with `use Math::RiceMath::Sequences qw(fibonacci_index);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$x` | `u128` | none (value) | The number to test. | 0 up to 2^128 - 1. |

**Result:** The index n, or `undef` when x is not a Fibonacci number. Test it with `defined`, because index 0 is valid.

**Errors:** None. This function throws no exception.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(fibonacci_index);

my $n = fibonacci_index(55);
print "index: $n\n";
print defined fibonacci_index(56) ? "found\n" : "none\n";
```

```text
index: 10
none
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

**Counting numbers**

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `Math::RiceMath::Sequences::binomial($n, $k)` (import it with `use Math::RiceMath::Sequences qw(binomial);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (count) | Number of things. | 0 up to 2^64 - 1. |
| `$k` | `u64` | none (count) | Number to pick. If k is more than n, the result is 0. | 0 up to 2^64 - 1. |

**Result:** A decimal string. Unit: none. C(n, k).

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(binomial);

print binomial(12, 5), "\n";
```

```text
792
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `Math::RiceMath::Sequences::catalan($n)` (import it with `use Math::RiceMath::Sequences qw(catalan);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (count) | Size or index. | 0 up. Above 1000 it always overflows. |

**Result:** A decimal string. Unit: none. Catalan number C(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(catalan);

print catalan(10), "\n";
```

```text
16796
```

**Method:** It builds each term from the term before it with an exact division.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `Math::RiceMath::Sequences::bell($n)` (import it with `use Math::RiceMath::Sequences qw(bell);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (count) | Size or index. | 0 up. From 64 up it always overflows `U64`. |

**Result:** A decimal string. Unit: none. Bell number B(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(bell);

print bell(10), "\n";
```

```text
115975
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `Math::RiceMath::Sequences::stirling2($n, $k)` (import it with `use Math::RiceMath::Sequences qw(stirling2);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (count) | Number of things. | 0 to 65535. |
| `$k` | `u32` | none (count) | Number of groups. If k is more than n, the result is 0. | 0 up. |

**Result:** A decimal string. Unit: none. S(n, k), the Stirling number of the second kind.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is more than 65535. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(stirling2);

print stirling2(5, 2), "\n";
```

```text
15
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `Math::RiceMath::Sequences::stirling1($n, $k)` (import it with `use Math::RiceMath::Sequences qw(stirling1);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (count) | Number of things. | 0 to 65535. |
| `$k` | `u32` | none (count) | Number of cycles. If k is more than n, the result is 0. | 0 up. |

**Result:** A decimal string. Unit: none. c(n, k), the unsigned Stirling number of the first kind.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is more than 65535. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(stirling1);

print stirling1(5, 2), "\n";
```

```text
50
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

**Factorials and figurate numbers**

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `Math::RiceMath::Sequences::factorial($n)` (import it with `use Math::RiceMath::Sequences qw(factorial);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (count) | The number. | 0 up. 20! is the last that fits `U64`. 34! is the last that fits `U128`. |

**Result:** A decimal string. Unit: none. n!.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(factorial);

print factorial(10), "\n";
```

```text
3628800
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `Math::RiceMath::Sequences::double_factorial($n)` (import it with `use Math::RiceMath::Sequences qw(double_factorial);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (count) | The number. | 0 up. 0!! is 1. |

**Result:** A decimal string. Unit: none. n!!.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(double_factorial);

print double_factorial(9), "\n";
```

```text
945
```

**Method:** It multiplies every second number with checked arithmetic.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `Math::RiceMath::Sequences::subfactorial($n)` (import it with `use Math::RiceMath::Sequences qw(subfactorial);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (count) | The number. | 0 up to 4294967295. !0 is 1. |

**Result:** A decimal string. Unit: none. !n, the number of derangements.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(subfactorial);

print subfactorial(5), "\n";
```

```text
44
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `Math::RiceMath::Sequences::polygonal($s, $n)` (import it with `use Math::RiceMath::Sequences qw(polygonal);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$s` | `u32` | none (count) | Number of sides. | 3 up to 4294967295. |
| `$n` | `u64` | none (count) | Index. | 0 up to 2^64 - 1. |

**Result:** A decimal string. Unit: none. The n-th s-gonal number.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `s` is less than 3. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(polygonal);

print polygonal(5, 10), "\n";
```

```text
145
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `Math::RiceMath::Sequences::pyramidal($s, $n)` (import it with `use Math::RiceMath::Sequences qw(pyramidal);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$s` | `u32` | none (count) | Number of sides. | 3 up to 4294967295. |
| `$n` | `u64` | none (count) | Number of layers. Zero layers give 0. | 0 up to 2^64 - 1. |

**Result:** A decimal string. Unit: none. The s-gonal pyramidal number: the sum of the first n s-gonal numbers.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `s` is less than 3. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(pyramidal);

print pyramidal(3, 4), "\n";
```

```text
20
```

**Method:** It sums the polygon layers with an exact formula.

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `Math::RiceMath::Sequences::polygonal_index($s, $x)` (import it with `use Math::RiceMath::Sequences qw(polygonal_index);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$s` | `u32` | none (count) | Number of sides. | 3 up to 4294967295. |
| `$x` | `u64` | none (value) | The number to test. | 0 up to 2^64 - 1. |

**Result:** The index n, or `undef` when x is not an s-gonal number. Test it with `defined`.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `s` is less than 3. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(polygonal_index);

my $n = polygonal_index( 5, 35 );
print "index: $n\n";
```

```text
index: 5
```

**Method:** It solves the polygon formula for n and checks the answer.

**Partition numbers**

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `Math::RiceMath::Sequences::partitions_into(\@out)` (import it with `use Math::RiceMath::Sequences qw(partitions_into);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@out` | `array reference` | none (count) | Buffer that you give. Its length is the number of terms. | At most 417 terms for `U64`, 1459 for `U128`. May be empty. |

**Result:** No value. On success `@out` holds, at place n, p(n), the number of partitions of n. The Perl limit is 1459 terms.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(partitions_into);

my @out = (0) x 10;
partitions_into( \@out );
print "@out\n";
```

```text
1 1 2 3 5 7 11 15 22 30
```

**Method:** It adds each part size in turn, with exact sums.

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `Math::RiceMath::Sequences::distinct_partitions_into(\@out)` (import it with `use Math::RiceMath::Sequences qw(distinct_partitions_into);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@out` | `array reference` | none (count) | Buffer that you give. Its length is the number of terms. | At most 792 terms for `U64`, 2822 for `U128`. May be empty. |

**Result:** No value. On success `@out` holds, at place n, q(n), the number of partitions of n into different parts. The Perl limit is 2822 terms.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(distinct_partitions_into);

my @out = (0) x 10;
distinct_partitions_into( \@out );
print "@out\n";
```

```text
1 1 1 2 2 3 4 5 6 8
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

**Prime numbers**

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `Math::RiceMath::Sequences::is_prime($n)` (import it with `use Math::RiceMath::Sequences qw(is_prime);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (value) | The number to test. | 0 up to 2^64 - 1. |

**Result:** True or false.

**Errors:** None. This function throws no exception.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(is_prime);

print is_prime(97) ? "prime\n" : "not prime\n";
print is_prime(91) ? "prime\n" : "not prime\n";
```

```text
prime
not prime
```

**Method:** It uses a fixed test that is correct for every `u64`.

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `Math::RiceMath::Sequences::next_prime($n)` (import it with `use Math::RiceMath::Sequences qw(next_prime);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (value) | The start number. The answer is above n, also when n is prime. | 0 up to 2^64 - 1. |

**Result:** A decimal string. Unit: none. The smallest prime above n.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): No prime above n fits `uint64`. The largest `uint64` prime is 18446744073709551557.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(next_prime);

print next_prime(100), "\n";
```

```text
101
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `Math::RiceMath::Sequences::prev_prime($n)` (import it with `use Math::RiceMath::Sequences qw(prev_prime);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (value) | The start number. | 3 up to 2^64 - 1. |

**Result:** A decimal string. Unit: none. The largest prime below n.

**Errors:**

- `Math::RiceMath::Sequences::Error::NoValue` (field `reason`): `n` is 2 or less, because no prime exists below 2. Pass 3 or more.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(prev_prime);

print prev_prime(100), "\n";
```

```text
97
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `Math::RiceMath::Sequences::primes_into(\@out)` (import it with `use Math::RiceMath::Sequences qw(primes_into);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@out` | `array reference` | none (count) | Buffer that you give. Its length is the number of primes. | Any length. It limits the count, not the size, of the primes. |

**Result:** No value. `@out` holds the first primes as decimal strings, starting at 2.

**Errors:** None. This function throws no exception.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(primes_into);

my @out = (0) x 5;
primes_into( \@out );
print "@out\n";
```

```text
2 3 5 7 11
```

**Method:** It walks the primes in order with a prime test.

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `Math::RiceMath::Sequences::nth_prime($n)` (import it with `use Math::RiceMath::Sequences qw(nth_prime);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u32` | none (index) | The place of the prime, counted from 1. | 1 up to 4294967295. |

**Result:** A decimal string. Unit: none. The n-th prime.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The n-th prime does not fit `uint64`.
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is 0. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(nth_prime);

print nth_prime(10), "\n";
```

```text
29
```

**Method:** It walks the primes in order and counts them.

**Divisors and multiplicative functions**

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `Math::RiceMath::Sequences::totient($n)` (import it with `use Math::RiceMath::Sequences qw(totient);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** A number or decimal string. Unit: none. Euler's totient of n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is 0. Pass 1 or more. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(totient);

print totient(36), "\n";
```

```text
12
```

**Method:** It splits n into prime factors and applies the product formula.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `Math::RiceMath::Sequences::mobius($n)` (import it with `use Math::RiceMath::Sequences qw(mobius);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** A number or decimal string. Unit: none. The Moebius value: -1, 0 or 1.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is 0. Pass 1 or more. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(mobius);

print mobius(30), "\n";
```

```text
-1
```

**Method:** It splits n into prime factors and looks at their powers.

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `Math::RiceMath::Sequences::divisor_count($n)` (import it with `use Math::RiceMath::Sequences qw(divisor_count);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** A number or decimal string. Unit: none. The number of divisors of n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is 0. Pass 1 or more. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(divisor_count);

print divisor_count(12), "\n";
```

```text
6
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `Math::RiceMath::Sequences::omega($n)` (import it with `use Math::RiceMath::Sequences qw(omega);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** A number or decimal string. Unit: none. The number of different prime factors of n.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is 0. Pass 1 or more. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(omega);

print omega(60), "\n";
```

```text
3
```

**Method:** It splits n into prime factors and counts them once each.

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `Math::RiceMath::Sequences::big_omega($n)` (import it with `use Math::RiceMath::Sequences qw(big_omega);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | `u64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** A number or decimal string. Unit: none. The number of prime factors of n, with repeats.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is 0. Pass 1 or more. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(big_omega);

print big_omega(60), "\n";
```

```text
4
```

**Method:** It splits n into prime factors and adds the powers.

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `Math::RiceMath::Sequences::divisor_sigma($k, $n)` (import it with `use Math::RiceMath::Sequences qw(divisor_sigma);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$k` | `u32` | none (count) | The power. | 0 up to 4294967295. |
| `$n` | `u64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** A decimal string. Unit: none. The sum of d to the power k over all divisors d of n.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): The exact answer is above the `u128` range (2^128 - 1). Use a smaller input.
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `n` is 0. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(divisor_sigma);

print divisor_sigma(1, 12), "\n";
```

```text
28
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

**Transforms of sequences**

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `Math::RiceMath::Sequences::binomial_transform(\@a, \@out)` (import it with `use Math::RiceMath::Sequences qw(binomial_transform);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@a` | `array reference` | none (value) | The input terms, counted from index 0. | At most 128 terms. Each term in -2^127 to 2^127 - 1. |
| `@out` | `array reference` | none (value) | Buffer that you give. | At least as long as `a`. |

**Result:** No value. On success `@out` holds the binomial transform of a.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `a` has more than 128 terms, or `out` is shorter than `a`. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(binomial_transform);

my @out = (0) x 4;
binomial_transform( [1, 1, 1, 1], \@out );
print "@out\n";
```

```text
1 2 4 8
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `Math::RiceMath::Sequences::inverse_binomial_transform(\@a, \@out)` (import it with `use Math::RiceMath::Sequences qw(inverse_binomial_transform);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@a` | `array reference` | none (value) | The input terms, counted from index 0. | At most 128 terms. Each term in -2^127 to 2^127 - 1. |
| `@out` | `array reference` | none (value) | Buffer that you give. | At least as long as `a`. |

**Result:** No value. On success `@out` holds the input terms of a binomial transform, back again.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `a` has more than 128 terms, or `out` is shorter than `a`. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(inverse_binomial_transform);

my @out = (0) x 4;
inverse_binomial_transform( [1, 2, 4, 8], \@out );
print "@out\n";
```

```text
1 1 1 1
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `Math::RiceMath::Sequences::mobius_transform(\@a, \@out)` (import it with `use Math::RiceMath::Sequences qw(mobius_transform);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@a` | `array reference` | none (value) | The input terms, counted from index 1. | Each term in -2^127 to 2^127 - 1. |
| `@out` | `array reference` | none (value) | Buffer that you give. | At least as long as `a`. |

**Result:** No value. On success `@out` holds the Moebius transform of a. Index 1 is `a[0]`.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `out` is shorter than `a`. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(mobius_transform);

my @out = (0) x 6;
mobius_transform( [1, 2, 3, 4, 5, 6], \@out );
print "@out\n";
```

```text
1 1 2 2 4 2
```

**Method:** It sums each term with the Moebius value of the quotient.

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `Math::RiceMath::Sequences::inverse_mobius_transform(\@a, \@out)` (import it with `use Math::RiceMath::Sequences qw(inverse_mobius_transform);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@a` | `array reference` | none (value) | The input terms, counted from index 1. | Each term in -2^127 to 2^127 - 1. |
| `@out` | `array reference` | none (value) | Buffer that you give. | At least as long as `a`. |

**Result:** No value. On success `@out` holds the sums of a over the divisors. Index 1 is `a[0]`.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `out` is shorter than `a`. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(inverse_mobius_transform);

my @out = (0) x 6;
inverse_mobius_transform( [1, -1, -1, 0, -1, 1], \@out );
print "@out\n";
```

```text
1 0 0 0 0 0
```

**Method:** It adds the terms at every divisor of each place.

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `Math::RiceMath::Sequences::euler_transform(\@a, \@out, \@work)` (import it with `use Math::RiceMath::Sequences qw(euler_transform);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@a` | `array reference` | none (value) | The input terms, counted from index 1. | Each term in -2^127 to 2^127 - 1. |
| `@out` | `array reference` | none (value) | Buffer that you give. | At least as long as `a`. |
| `@work` | `array reference` | none (value) | Scratch buffer. | At least as long as `a`. |

**Result:** No value. On success `@out` holds the Euler transform of a, from index 1.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `out` or `work` is shorter than `a`. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(euler_transform);

my @out = (0) x 6;
my @work = (0) x 6;
euler_transform( [1, 1, 1, 1, 1, 1], \@out, \@work );
print "@out\n";
```

```text
1 2 3 5 7 11
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `Math::RiceMath::Sequences::inverse_euler_transform(\@b, \@out, \@work)` (import it with `use Math::RiceMath::Sequences qw(inverse_euler_transform);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@b` | `array reference` | none (value) | The input terms, counted from index 1. | Each term in -2^127 to 2^127 - 1. |
| `@out` | `array reference` | none (value) | Buffer that you give. | At least as long as `b`. |
| `@work` | `array reference` | none (value) | Scratch buffer. | At least as long as `b`. |

**Result:** No value. On success `@out` holds the terms that an Euler transform turned into b, from index 1.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `out` or `work` is shorter than `b`. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(inverse_euler_transform);

my @out = (0) x 6;
my @work = (0) x 6;
inverse_euler_transform( [1, 2, 3, 5, 7, 11], \@out, \@work );
print "@out\n";
```

```text
1 1 1 1 1 1
```

**Method:** It solves for each term in turn with exact arithmetic.

**Recurrences**

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `Math::RiceMath::Sequences::berlekamp_massey(\@seq, $p, \@out, \@work)` (import it with `use Math::RiceMath::Sequences qw(berlekamp_massey);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@seq` | `array reference` | none (value) | The terms. | Each below `p`. |
| `$p` | `u64` | none (count) | The prime modulus. | A prime, 2 up to 2^64 - 1. |
| `@out` | `array reference` | none (value) | Buffer for the coefficients. | At least as long as `seq`. |
| `@work` | `array reference` | none (value) | Scratch buffer. | At least 2 times the length of `seq`, plus 2. |

**Result:** The length L of the shortest rule. The first L places of `@out` hold its coefficients as decimal strings.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `p` is not prime, a term is `p` or more, or a buffer is too short. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(berlekamp_massey);

my @seq  = ( 1, 1, 2, 3, 5, 8, 13, 21 );
my @out  = (0) x @seq;
my @work = (0) x ( 2 * @seq + 2 );
my $order = berlekamp_massey( \@seq, 1000000007, \@out, \@work );
print "$order: @out[0 .. $order - 1]\n";
```

```text
2: 1 1
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `Math::RiceMath::Sequences::guess_linear_recurrence(\@seq, \@out, \@work)` (import it with `use Math::RiceMath::Sequences qw(guess_linear_recurrence);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@seq` | `array reference` | none (value) | The terms. | Each term in -2^127 to 2^127 - 1. |
| `@out` | `array reference` | none (value) | Buffer for the coefficients. | At least as long as `seq`. |
| `@work` | `array reference` | none (value) | Scratch buffer. | At least 5 times the length of `seq`, plus 2. |

**Result:** The length L, or `undef` when no such rule exists. The first L places of `@out` hold the coefficients as decimal strings.

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `out` or `work` is too short. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(guess_linear_recurrence);

my @seq  = ( 1, 1, 2, 3, 5, 8, 13, 21 );
my @out  = (0) x @seq;
my @work = (0) x ( 5 * @seq + 2 );
my $order = guess_linear_recurrence( \@seq, \@out, \@work );
print "$order: @out[0 .. $order - 1]\n";
```

```text
2: 1 1
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `Math::RiceMath::Sequences::linear_recurrence_nth(\@coeffs, \@init, $n, \@work)` (import it with `use Math::RiceMath::Sequences qw(linear_recurrence_nth);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@coeffs` | `array reference` | none (value) | The coefficients, the one for the previous term first. | At least 1. Each in -2^127 to 2^127 - 1. |
| `@init` | `array reference` | none (value) | The first terms. | As many as `coeffs`. |
| `$n` | `u64` | none (index) | The index of the term, from 0. | 0 up to 2^64 - 1. It takes n steps, so a very large n is slow. |
| `@work` | `array reference` | none (value) | Scratch buffer. | At least as long as `coeffs`. |

**Result:** A decimal string. Unit: none. The exact term a(n).

**Errors:**

- `Math::RiceMath::Sequences::Error::Overflow` (field `reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `coeffs` is empty, `init` has another length, or `work` is too short. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(linear_recurrence_nth);

my @work = (0) x 2;
print linear_recurrence_nth( [ 1, 1 ], [ 0, 1 ], 10, \@work ), "\n";
```

```text
55
```

**Method:** It runs the rule n times with checked arithmetic.

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `Math::RiceMath::Sequences::linear_recurrence_nth_mod(\@coeffs, \@init, $n, $p, \@work)` (import it with `use Math::RiceMath::Sequences qw(linear_recurrence_nth_mod);`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `@coeffs` | `array reference` | none (value) | The coefficients. | At least 1. Each below `p`. |
| `@init` | `array reference` | none (value) | The first terms. | As many as `coeffs`. Each below `p`. |
| `$n` | `u64` | none (index) | The index of the term, from 0. | 0 up to 2^64 - 1. |
| `$p` | `u64` | none (count) | The modulus. | 2 up to 2^64 - 1. |
| `@work` | `array reference` | none (value) | Scratch buffer. | At least 4 times the length of `coeffs`. |

**Result:** A decimal string. Unit: none. The term a(n) modulo p.

**Errors:**

- `Math::RiceMath::Sequences::Error::InvalidInput` (fields `name` and `reason`): `p` is less than 2, `coeffs` is empty, a value is `p` or more, `init` has another length, or `work` is too short. Correct the argument that `name` gives.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Sequences qw(linear_recurrence_nth_mod);

my @work = (0) x 8;
print linear_recurrence_nth_mod( [ 1, 1 ], [ 0, 1 ], 1000, 1000000007, \@work ), "\n";
```

```text
517691607
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

## Errors

A failed call throws an object. Its class is one of three, all in the family `Math::RiceMath::Sequences::Error`:

| Class (after `Math::RiceMath::Sequences::Error::`) | Meaning | Fields |
|---|---|---|
| `InvalidInput` | An argument is outside its limits, or a buffer is too short. | `name`, `reason` |
| `Overflow` | The result, or a step on the way, does not fit its range. | `reason` |
| `NoValue` | No value exists. Only `prev_prime` gives it, for n of 2 or less. | `reason` |

Catch the exception with `eval`. Save `$@` at once, because the next statement can reset it. Then test `ref $error` and call `$error->isa('Math::RiceMath::Sequences::Error::Overflow')`. The methods `kind`, `name`, `reason` and `message` give the details. Printing the object gives the message. The quick start shows the full pattern.

A missing answer is not an error: `fibonacci_index`, `polygonal_index` and `guess_linear_recurrence` return `undef`. Test them with `defined`, because index 0 is a valid answer. After a failed call that writes into an array, do not use that array.

## Number types

- **Whole-number results:** a decimal string, for example `'6765'`. A result can be larger than 2^64, and a Perl number cannot hold it exactly. Use `Math::BigInt` for more exact arithmetic on it.
- **Large inputs:** pass them as quoted decimal strings, so that Perl does not round them through a floating-point number.
- **`u32`, `u64` and `u128`:** unsigned whole numbers below 2^32, 2^64 and 2^128. Unsigned sequence results use the `u128` range.
- **`i128`:** a signed whole number from -2^127 to 2^127 - 1. The transforms and the exact recurrence use it.
- **Arrays:** you pass them as array references. A result array (`out` or `work`) must have its length before the call.
- **True and false:** `is_prime` returns a true or false value.

## Accuracy

All results are exact whole numbers. The module does not use floating-point numbers, so it never rounds. The tests compare each function with a table of reference values. A separate program made this table from the definitions of the sequences. The tests compare every value digit by digit. The largest error is 0. Any difference fails a test. Other tests check rules that must hold, such as: an inverse transform undoes its transform.

## Release notes

Newest first. Only changes that a Perl user can see are listed.

- **Unreleased:** each page now has a plain-language section for every function.
- **Version 0.1.1:** the first Perl version. It is in this repository and not on CPAN. It has all 38 functions.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-sequences/issues).

## Technical notes

This part is for people who work on the module.

- The module is a pure Perl port of the Rust crate. It uses core `Math::BigInt` for exact arithmetic. It keeps the Rust integer ranges and the Rust order of overflow checks. An overflow can happen before a cancellation, even if the final term would fit.
- Transforms write only the first N places of `out`. Places after N stay as they were.
- The Moebius and Euler transforms count from index 1. The first term is at array place 0.
- Euler division truncates toward zero.
- A recurrence has the form `a_i = c_1*a_(i-1) + ... + c_L*a_(i-L)`. `init` holds `a_0` to `a_(L-1)`. The modular function accepts a composite modulus. `berlekamp_massey` needs a prime. An integer guess must verify against all input terms with `2*L <= N`.
- `perl/t/20-docs.t` runs each example block of this page and compares its output with the text block after it.
- The gate (`tools/gate.sh`) compiles each Perl file with `perl -Iperl/lib -c`, checks the POD, runs `perlcritic` and `perltidy` when they exist, and runs `prove -I perl/lib -r perl/t`. It ends with `GATE GREEN`.
- More detail is in the POD of the files in `perl/lib/Math/RiceMath/Sequences/`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
