# ricemath-sequences

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

## In plain words

**Number types:** Each function `name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. For example, `factorial(5.0)` gives `120.0`, `factorial_f32(5.0_f32)` gives `120.0`, `factorial_u(5.0)` gives `120.0`, and `factorial_ratio(5)` gives the exact ratio `120/1`. A ratio result is exact when the function has an exact formula in `docs/number-forms.tsv`; otherwise it is rounded once to `f64`. A 64-bit integer that `f64` cannot hold is an error. The full list is in `docs/number-forms.tsv`.

This library counts things and finds patterns in whole numbers. Every answer is exact: it never rounds, and it gives an error when a result is too big for the number type that you chose.

**What you can do with it:**

- Count the ways to choose, order or group things: [binomial](#binomial), [factorial](#factorial), [bell](#bell), [stirling2](#stirling2) and [catalan](#catalan).
- Get one term of a famous list, or fill a list with the first terms: [fibonacci](#fibonacci), [lucas](#lucas), [fibonacci_into](#fibonacci_into) and [partitions_into](#partitions_into).
- Test a number, or find a nearby one: [is_prime](#is_prime), [next_prime](#next_prime), [prev_prime](#prev_prime) and [nth_prime](#nth_prime).
- Find the properties of a number from its divisors: [totient](#totient), [divisor_count](#divisor_count), [divisor_sigma](#divisor_sigma) and [mobius](#mobius).
- Turn one list into another, and back: [binomial_transform](#binomial_transform), [mobius_transform](#mobius_transform) and [euler_transform](#euler_transform).
- Find the rule behind a list, then compute a far-away term: [guess_linear_recurrence](#guess_linear_recurrence), [berlekamp_massey](#berlekamp_massey) and [linear_recurrence_nth_mod](#linear_recurrence_nth_mod).

**Who uses it:**

- Students of discrete mathematics, who check hand counts of choices, groupings and partitions.
- Number theorists, who test primes and compute the divisor functions of a number.
- Programmers of codes and hash tables, who need a prime of a given size ([next_prime](#next_prime)).
- Contest and puzzle writers, who need a term of a recurrence for a very large index, modulo a prime ([linear_recurrence_nth_mod](#linear_recurrence_nth_mod)).
- Researchers who study integer sequences, and who want the rule behind the first terms of a list.

**Main topics:**

- [Integer sequences](https://en.wikipedia.org/wiki/Integer_sequence): ordered lists of whole numbers. The library gives the [Fibonacci numbers](https://en.wikipedia.org/wiki/Fibonacci_sequence) and the [Lucas numbers](https://en.wikipedia.org/wiki/Lucas_sequence).
- [Combinatorics](https://en.wikipedia.org/wiki/Combinatorics): the art of counting. The library counts [binomial coefficients](https://en.wikipedia.org/wiki/Binomial_coefficient), [Catalan numbers](https://en.wikipedia.org/wiki/Catalan_number), [Bell numbers](https://en.wikipedia.org/wiki/Bell_number) and [Stirling numbers](https://en.wikipedia.org/wiki/Stirling_numbers_of_the_second_kind).
- [Factorials](https://en.wikipedia.org/wiki/Factorial) and [polygonal numbers](https://en.wikipedia.org/wiki/Polygonal_number): products of whole numbers, and dot patterns.
- [Integer partitions](https://en.wikipedia.org/wiki/Partition_(number_theory)): the ways to write a number as a sum.
- [Prime numbers](https://en.wikipedia.org/wiki/Prime_number): a test, a next and previous prime, and a table of primes.
- [Arithmetic functions](https://en.wikipedia.org/wiki/Arithmetic_function): the [totient](https://en.wikipedia.org/wiki/Euler%27s_totient_function), the [Möbius function](https://en.wikipedia.org/wiki/M%C3%B6bius_function) and the [divisor functions](https://en.wikipedia.org/wiki/Divisor_function).
- [Sequence transforms](https://en.wikipedia.org/wiki/Binomial_transform): the binomial, Möbius and [Euler](https://en.wikipedia.org/wiki/Euler_transform) transforms.
- [Linear recurrences](https://en.wikipedia.org/wiki/Constant-recursive_sequence): terms of a rule that uses earlier terms, and the [Berlekamp-Massey algorithm](https://en.wikipedia.org/wiki/Berlekamp%E2%80%93Massey_algorithm) that finds such a rule.

**Example:** how many ways exist to pick 5 players from a team of 12? The call `binomial::<u64>(12, 5)` gives `Ok(792)`. The 90th Fibonacci number is also exact:

```rust
use ricemath_sequences::{fibonacci, lucas};
assert_eq!(fibonacci::<u64>(90), Ok(2_880_067_194_370_816_120));
assert_eq!(lucas::<u128>(100), Ok(792_070_839_848_372_253_127));
assert!(fibonacci::<u64>(100).is_err()); // F(100) is above u64::MAX
```

In the Rust library, the type <abbr title="an unsigned whole-number type of 64 bits; its largest value is 18446744073709551615">`u64`</abbr> or <abbr title="an unsigned whole-number type of 128 bits; it holds numbers up to about 3.4 x 10^38">`u128`</abbr> sets how big a result may be. A [buffer](https://en.wikipedia.org/wiki/Data_buffer) is a list that you pass in, and the function writes its answer there.

## Words to know

- **[Sequence](https://en.wikipedia.org/wiki/Integer_sequence):** a list of numbers in a fixed order, for example 1, 1, 2, 3, 5, 8.
- **Term:** one number in a sequence. The first term has index 0, unless the text says "indexed from 1".
- **Index:** the place of a term in the sequence.
- **[Prime number](https://en.wikipedia.org/wiki/Prime_number):** a whole number above 1 that only 1 and itself divide with no remainder.
- **[Divisor](https://en.wikipedia.org/wiki/Divisor):** a number that divides another number with no remainder. The divisors of 6 are 1, 2, 3 and 6.
- **[Factorial](https://en.wikipedia.org/wiki/Factorial):** the product of all whole numbers from 1 up to n. It is written n!.
- **[Binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient):** the number of ways to pick k things from n things when the order does not matter.
- **[Partition](https://en.wikipedia.org/wiki/Partition_(number_theory)):** a way to write a number as a sum of smaller whole numbers. The order does not matter.
- **[Recurrence](https://en.wikipedia.org/wiki/Recurrence_relation):** a rule that gives each term from the terms before it.
- **[Modulus](https://en.wikipedia.org/wiki/Modular_arithmetic):** the number that you divide by to get a remainder. "Modulo p" means "the remainder after division by p".
- **[Overflow](https://en.wikipedia.org/wiki/Integer_overflow):** the answer is too big for the number type. The library returns an error and not a wrong number.
- **Transform:** a rule that turns one sequence into another sequence.
- **[Buffer](https://en.wikipedia.org/wiki/Data_buffer):** a list that you give to the function. The function writes its answer into it.
- **[Permutation](https://en.wikipedia.org/wiki/Permutation):** one way to put things in a row.
- **[Cycle of a permutation](https://en.wikipedia.org/wiki/Cyclic_permutation):** a ring of things that move to each other's places, as people at a round table.
- **[Prime factorization](https://en.wikipedia.org/wiki/Integer_factorization):** the way to write a number as a product of primes, for example 12 = 2 x 2 x 3.
- **[Finite field](https://en.wikipedia.org/wiki/Finite_field):** a set of numbers with exact addition, subtraction, multiplication and division. The remainders modulo a prime p form one.
- **[Linear recurrence](https://en.wikipedia.org/wiki/Constant-recursive_sequence):** a recurrence where each term is a sum of earlier terms, each times a fixed coefficient.
- **<abbr title="a fixed number that multiplies one earlier term in a recurrence">Coefficient</abbr>:** the fixed number that multiplies one earlier term in a linear recurrence.
- **<abbr title="each step of the work tests whether the value still fits the number type, and the library stops with an error when it does not">Checked arithmetic</abbr>:** each step of the work tests for overflow, so a wrong number never comes out.

## How the parts fit together

The functions form eight groups. Most of them stand alone. The arrows in the drawing show the usual order of use.

![A map of the function groups. Counting numbers, factorials, Fibonacci and partitions stand alone. Primes lead to the divisor functions, which lead to the transforms. Berlekamp-Massey leads to the guess function and then to the recurrence terms](../images/call-map.svg)

- **Fibonacci and Lucas numbers:** [fibonacci](#fibonacci) and [lucas](#lucas) give one term. [fibonacci_into](#fibonacci_into) gives a list. [fibonacci_index](#fibonacci_index) is the reverse of `fibonacci`.
- **Counting numbers:** [binomial](#binomial), [catalan](#catalan), [bell](#bell), [stirling2](#stirling2) and [stirling1](#stirling1). `bell` is the sum of `stirling2` over all k.
- **Perl factors and prime counts:** `is_prime_u128`, `factor_u128`, `radical`, `abc_quality`, `prime_count` and `prime_count_work_len` are available from `Math::RiceMath::Sequences`. The wide sequence forms use their existing names without `_u128` and default to 128 bits. The zigzag workspace is internal. See [the Perl page](../perl.md).
- **Named numbers:** [motzkin](#motzkin), [schroeder_large](#schroeder_large), [schroeder_small](#schroeder_small), [zigzag](#zigzag), [bernoulli](#bernoulli) and [genocchi](#genocchi). New in R, Perl and Java: all six (R: `motzkin(10)`; Perl: `Math::RiceMath::Sequences::motzkin(10)`; Java: `Sequences.motzkin(10)`). They return exact numbers; `bernoulli` returns a fraction. Each language makes its own work memory for `zigzag`, `bernoulli` and `genocchi`. R does not expose `prime_count` or `zigzag_work_len`; Perl has `prime_count` and `prime_count_work_len` but no `zigzag_work_len`. Java has `primeCount`, `primeCountWorkLen` and `zigzagWorkLen`; `primeCount` allocates native work memory that grows with the square root of x. See [the Perl page](../perl.md), [r/README.md](../../r/README.md) and [java/README.md](../../java/README.md).
- **Named numbers in C#, Fortran, Excel XLL and COBOL:** C# has `Motzkin`, `SchroederLarge`, `SchroederSmall`, `Zigzag`, `Bernoulli` and `Genocchi` (and `U128` forms). Fortran has the routines `rm_motzkin`, `rm_schroeder_large`, `rm_schroeder_small`, `rm_zigzag`, `rm_bernoulli`, `rm_genocchi` and `rm_prime_count`. Excel XLL has `SEQUENCES.MOTZKIN`, `SEQUENCES.SCHROEDER_LARGE`, `SEQUENCES.SCHROEDER_SMALL` and `SEQUENCES.ZIGZAG` (64-bit forms), plus `SEQUENCES.PRIME_COUNT`, `SEQUENCES.ZIGZAG_WORK_LEN` and `SEQUENCES.PRIME_COUNT_WORK_LEN`. It also has `SEQUENCES.RADICAL`, `SEQUENCES.ABC_QUALITY` and `SEQUENCES.VERSION`. Wide inputs, wide results and exact records have technical exclusions in [language coverage](../language-coverage.md). COBOL calls the C functions directly. See [csharp/README.md](../../csharp/README.md), [fortran/README.md](../../fortran/README.md), [the Excel XLL page](../excel-xll.md) and [cobol/README.md](../../cobol/README.md).
- **Factorials and figurate numbers:** [factorial](#factorial), [double_factorial](#double_factorial) and [subfactorial](#subfactorial); [polygonal](#polygonal), [pyramidal](#pyramidal) and the reverse [polygonal_index](#polygonal_index).
- **Partition numbers:** [partitions_into](#partitions_into) and [distinct_partitions_into](#distinct_partitions_into) fill a list. [euler_transform](#euler_transform) gives the same list from a list of ones.
- **Prime numbers:** [is_prime](#is_prime) is the base. [next_prime](#next_prime), [prev_prime](#prev_prime), [primes_into](#primes_into) and [nth_prime](#nth_prime) call it.
- **Java factor functions:** `Sequences.isPrimeU128` returns the three primality outcomes. `factor` returns prime and exponent records; `factorU128` also returns the unsplit remainder. `radical` gives the product of distinct prime divisors, and `abcQuality` gives the approximate logarithmic quality. See [the Java page](../../java/README.md) for inputs and errors.
- **Divisors:** [totient](#totient), [mobius](#mobius), [divisor_count](#divisor_count), [divisor_sigma](#divisor_sigma), [omega](#omega) and [big_omega](#big_omega). They share one prime split of the number. New in Ada: all of them (for example `Totient (12)` gives 4, `Mobius (30)` gives -1, `Divisor_Sigma (1, 12)` gives 28; errors: `Invalid_Input` for n = 0, `Overflow` for a sum above `U128`). See [the Ada page](../ada.md).
- **Transforms:** [binomial_transform](#binomial_transform) and its inverse, [mobius_transform](#mobius_transform) and its inverse, and [euler_transform](#euler_transform) and its inverse. Each pair undoes itself.
- **Recurrences:** the usual order is: find the rule with [guess_linear_recurrence](#guess_linear_recurrence), or with [berlekamp_massey](#berlekamp_massey) modulo a prime. Then get terms with [linear_recurrence_nth](#linear_recurrence_nth) (exact, small index) or [linear_recurrence_nth_mod](#linear_recurrence_nth_mod) (remainder, any index).

Use `fibonacci_into` for a list and `fibonacci` for one term. Use `linear_recurrence_nth_mod` instead of `linear_recurrence_nth` when the index is large.

## Fibonacci and Lucas numbers

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Inputs:** `n`: the index, a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The output type is `u64` (up to n = 93) or `u128` (up to n = 186).

**Result:** The Fibonacci number F(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

**More detail:** The result is the n-th term of the [Fibonacci sequence](https://en.wikipedia.org/wiki/Fibonacci_sequence): 0, 1, 1, 2, 3, 5, 8, and so on. The rule is F(n) = F(n-1) + F(n-2). The function runs this rule from the start and stops at the first sum that does not fit. A term never exceeds the final result, so an overflow of a step is an overflow of the answer. For example, F(10) is 55, and F(93) = 12200160415121876738 is the last one that fits `u64`.

**How it fits:** Use [fibonacci_into](#fibonacci_into) for many terms, and [fibonacci_index](#fibonacci_index) for the reverse question. [lucas](#lucas) has the same rule with other start values, and [linear_recurrence_nth_mod](#linear_recurrence_nth_mod) gives a remainder at a huge index.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Inputs:** `n`: the index, a whole number from 0 up. L(0) is 2 and L(1) is 1. The output type is `u64` or `u128`.

**Result:** The Lucas number L(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

**More detail:** The [Lucas numbers](https://en.wikipedia.org/wiki/Lucas_sequence) follow the Fibonacci rule L(n) = L(n-1) + L(n-2), but they start with L(0) = 2 and L(1) = 1. The first terms are 2, 1, 3, 4, 7, 11. The function adds step by step with checked arithmetic. L(10) is 123. Each Lucas number is at least as big as the Fibonacci number with the same index, so it leaves the output type no later.

**How it fits:** Compare it with [fibonacci](#fibonacci), which has the same rule and start values 0 and 1. For other start values and coefficients, use [linear_recurrence_nth](#linear_recurrence_nth).

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms. It can hold at most 94 terms for `u64` or 187 for `u128`.

**Result:** `out[i]` holds F(i) for each place i.

**It fails when:** A term does not fit the output type.

**Method:** It adds the two previous terms along the buffer.

**More detail:** The function writes F(0), F(1), F(2) and so on into your buffer, one place for each Fibonacci number. It adds the two previous places, so it does much less work than many calls of `fibonacci`. The buffer length is the count of terms, so a buffer of length n holds F(0) to F(n-1). An empty buffer is fine. After an error, do not read the buffer.

**How it fits:** Call [fibonacci](#fibonacci) when you need one term only. Pair it with [fibonacci_index](#fibonacci_index) to look up a value in the list.

### `fibonacci_index`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Inputs:** `x`: any `u128` value, 0 or more.

**Result:** `Some(n)` when x is the Fibonacci number F(n), and `None` otherwise.

**It fails when:** It never fails.

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

**More detail:** Every [Fibonacci number](https://en.wikipedia.org/wiki/Fibonacci_sequence) has one place in the sequence, and this function finds that place. It walks up the Fibonacci numbers until the value is reached or passed. The walk is short, because F(186) is the largest Fibonacci number in `u128`. Note that 1 is both F(1) and F(2), and the function returns 1 for it. For 144 it returns 12, and for 145 it returns `None`.

**How it fits:** It is the reverse of [fibonacci](#fibonacci). Use [fibonacci_into](#fibonacci_into) when you want the whole list instead.

## Counting numbers

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Inputs:** `n`: the number of things, 0 to `u64::MAX`. `k`: the number to pick, 0 to `u64::MAX`. When k is more than n, the answer is 0.

**Result:** The binomial coefficient C(n, k).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

**More detail:** The result is the [binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient) C(n, k), the entry of [Pascal's triangle](https://en.wikipedia.org/wiki/Pascal%27s_triangle) in row n and place k. Its formula is n! / (k! (n-k)!). The function uses the smaller of k and n-k, and it multiplies and divides one factor at a time. Each division is exact. For example, C(5, 2) is 10 and C(12, 5) is 792.

**How it fits:** [factorial](#factorial) counts all orders, while `binomial` ignores the order. [catalan](#catalan) is built from a binomial coefficient, and [binomial_transform](#binomial_transform) uses these coefficients as weights.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Inputs:** `n`: a whole number from 0 up. Values above 1000 always overflow.

**Result:** The Catalan number C(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It builds each term from the term before it with an exact division.

**More detail:** The [Catalan numbers](https://en.wikipedia.org/wiki/Catalan_number) are 1, 1, 2, 5, 14, 42, and so on. The n-th one is C(2n, n) / (n+1). The function uses the rule C(m) = C(m-1) (4m-2) / (m+1), and each division is exact. It counts, for example, the correct ways to place 3 pairs of brackets: the answer is 5. A value of n above 1000 overflows at once.

**How it fits:** The formula is close to [binomial](#binomial). For other counts of ways to group things, see [bell](#bell) and [stirling2](#stirling2).

### `motzkin`

**In plain words:** Tells you the n-th Motzkin number. It counts the paths of length n that go up, level or down and return to the start without going below it.

**Inputs:** `n`: a whole number from 0 up (a count of steps). No unit.

**Result:** The Motzkin number: 1, 1, 2, 4, 9, 21, 51, 127, 323, 835.

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Example:** `motzkin::<u64>(5)` gives 21.

**Method:** It sums binomial(n, 2k) times the Catalan number C(k) over k, with checked operations.

### `schroeder_large`

**In plain words:** Tells you the n-th large Schroeder number. It counts the paths from (0,0) to (n,n) with east, north and diagonal steps that stay on or below the diagonal.

**Inputs:** `n`: a whole number from 0 up. No unit.

**Result:** The large Schroeder number: 1, 2, 6, 22, 90, 394, 1806, 8558.

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Example:** `schroeder_large::<u64>(3)` gives 22.

**Method:** It sums binomial(n+k, 2k) times the Catalan number C(k) over k = 0 to n.

### `schroeder_small`

**In plain words:** Tells you the n-th small Schroeder number. It is half of the large one for n of 1 or more, and 1 for n = 0.

**Inputs:** `n`: a whole number from 0 up. No unit.

**Result:** The small Schroeder number: 1, 1, 3, 11, 45, 197.

**It fails when:** The exact answer, or a term of the sum, does not fit the output type (`u64` or `u128`).

**Example:** `schroeder_small::<u64>(3)` gives 11.

**Method:** It halves the exact sum of the large number, using one extra carry bit.

### `zigzag_work_len`

**In plain words:** Tells you how much work memory `zigzag`, `bernoulli` and `genocchi` need for the index n.

**Inputs:** `n`: a whole number from 0 up. The unit is entries, not bytes.

**Result:** The length 2 (n + 1), saturating at the largest `usize`.

**It fails when:** It does not fail.

**Example:** `zigzag_work_len(4)` gives 10.

**Method:** It returns two rows of n + 1 entries.

### `zigzag`

**In plain words:** Tells you the n-th Euler zigzag number. It counts the permutations of n things that alternate up and down.

**Inputs:** `n`: a whole number from 0 up. `work`: a slice of `u128` with at least `zigzag_work_len(n)` entries; the call overwrites it.

**Result:** The zigzag number: 1, 1, 1, 2, 5, 16, 61, 272, 1385, 7936, 50521.

**It fails when:** The exact answer does not fit the output type, or `work` is too short (`InvalidInput` named work).

**Example:** `zigzag::<u64>(5, &mut work)` with a 12-entry `work` gives 16.

**Method:** It builds the Seidel triangle one row at a time with checked sums.

### `bernoulli`

**In plain words:** Tells you the n-th Bernoulli number as a reduced fraction. It has B_1 = -1/2.

**Inputs:** `n`: a whole number from 0 up; values of 64 or more overflow. `work`: as for `zigzag`.

**Result:** A pair: a signed numerator and a positive denominator. For odd n of 3 or more it is 0/1.

**It fails when:** `n * zigzag(n-1)` or the denominator does not fit `u128` (`Overflow`), or `work` is too short (`InvalidInput` named work).

**Example:** `bernoulli(16, &mut work)` gives -3617/510.

**Method:** For even n it uses B_n = (-1)^(n/2+1) n zigzag(n-1) / (2^n (2^n - 1)) and a gcd.

### `genocchi`

**In plain words:** Tells you the n-th Genocchi number, 2 (1 - 2^n) B_n. It is always a whole number.

**Inputs:** `n`: a whole number from 0 up. `work`: as for `zigzag`.

**Result:** The Genocchi number (signed, `i128`): 1, -1, 0, 1, 0, -3, 0, 17, 0, -155 for n = 1 to 10; G_0 = 0.

**It fails when:** `n * zigzag(n-1)` does not fit `u128` (`Overflow`), or `work` is too short (`InvalidInput` named work).

**Example:** `genocchi(8, &mut work)` gives 17.

**Method:** For even n it uses G_n = (-1)^(n/2) n zigzag(n-1) / 2^(n-1), an exact division.

### `prime_count_work_len`

**In plain words:** Tells you how much work memory `prime_count` needs for x.

**Inputs:** `x`: a whole number from 0 up. The unit is entries, not bytes.

**Result:** The length 2 (floor(sqrt(x)) + 1), saturating at the largest `usize`.

**It fails when:** It does not fail.

**Example:** `prime_count_work_len(100)` gives 22.

**Method:** It returns two arrays of floor(sqrt(x)) + 1 entries.

### `prime_count`

**In plain words:** Tells you how many primes are at most x.

**Inputs:** `x`: a whole number from 0 up, tested to 10^10. `work`: a slice of `u64` with at least `prime_count_work_len(x)` entries; the call overwrites it (not needed for x below 2).

**Result:** The count of primes up to x.

**It fails when:** `work` is too short (`InvalidInput` named work).

**Example:** `prime_count(100, &mut work)` gives 25.

**Method:** It starts with S(v) = v - 1 for every v = floor(x/i) and removes the multiples of each prime p with p squared at most x. The cost is about x to the power 3/4.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Inputs:** `n`: the size of the set, a whole number. Values of 64 or more always overflow.

**Result:** The Bell number B(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

**More detail:** The [Bell number](https://en.wikipedia.org/wiki/Bell_number) B(n) counts the ways to split a set of n things into any number of non-empty groups. B(3) is 5. The function builds the Bell triangle: each row starts with the last entry of the row above, and each next entry is the sum of the entry before it and the entry above it. B(n) is the last entry of row n-1 (see the drawing below). B(n) does not fit `u128` for n of 64 or more.

**How it fits:** B(n) is the sum of [stirling2](#stirling2) over all group counts k. For sums of whole numbers instead of splits of a set, see [partitions_into](#partitions_into).

![The Bell triangle for rows 0 to 3, with the last entry of each row marked as a Bell number](../images/bell-triangle.svg)

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Inputs:** `n`: the number of things, 0 to 65535. `k`: the number of groups, a whole number. When k is more than n, the answer is 0.

**Result:** The Stirling number of the second kind S(n, k).

**It fails when:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It updates a narrow band of values with an exact sum for each group.

**More detail:** The [Stirling number of the second kind](https://en.wikipedia.org/wiki/Stirling_numbers_of_the_second_kind) S(n, k) counts the ways to split n different things into k non-empty groups. S(3, 2) is 3. The function keeps one narrow band of values and adds one group at a time with the rule S(m, j) = S(m-1, j-1) + j S(m-1, j). When k is 2 or more and n-k is 128 or more, the answer is too big for `u128` and the function says so at once.

**How it fits:** Add S(n, k) over all k to get [bell](#bell)(n). [stirling1](#stirling1) is the partner that counts cycles instead of groups.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Inputs:** `n`: the number of things, 0 to 65535. `k`: the number of cycles, a whole number. When k is more than n, the answer is 0.

**Result:** The unsigned Stirling number of the first kind c(n, k).

**It fails when:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It updates a narrow band of values with an exact sum for each cycle.

**More detail:** The unsigned [Stirling number of the first kind](https://en.wikipedia.org/wiki/Stirling_numbers_of_the_first_kind) c(n, k) counts the permutations of n things that have exactly k cycles. c(3, 2) is 3. The function keeps a narrow band of values and uses the rule c(m, j) = c(m-1, j-1) + (m-1) c(m-1, j). Add c(n, k) over all k to get n!. When n-k is 35 or more, the answer is too big for `u128`.

**How it fits:** The sum over k gives [factorial](#factorial)(n), and [stirling2](#stirling2) is the partner for groups of a set. [subfactorial](#subfactorial) counts the permutations that have no cycle of length 1.

## Factorials and figurate numbers

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Inputs:** `n`: a whole number from 0 up. 0! is 1. The last fit is 20! for `u64` and 34! for `u128`.

**Result:** n!

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

**More detail:** The [factorial](https://en.wikipedia.org/wiki/Factorial) n! is the number of ways to put n different things in a row. The function multiplies 2 by 3 by 4 up to n, with checked arithmetic. It gives 120 for n = 5. By the usual rule 0! is 1. The last factorial that fits is 20! for `u64` and 34! for `u128`.

**How it fits:** [binomial](#binomial) divides out the order, and [double_factorial](#double_factorial) skips every second factor. [subfactorial](#subfactorial) counts the orders in which no thing stays in place.

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Inputs:** `n`: a whole number from 0 up. 0!! is 1.

**Result:** n!!

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It multiplies every second number with checked arithmetic.

**More detail:** The [double factorial](https://en.wikipedia.org/wiki/Double_factorial) n!! multiplies n, n-2, n-4 and so on, down to 1 (n odd) or 2 (n even). For n = 6 the product is 6 x 4 x 2 = 48. The function multiplies from the small end, so each partial product is at most the result. 0!! is 1.

**How it fits:** Compare it with [factorial](#factorial), which uses every factor. Both are exact and both report an overflow as an error.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Inputs:** `n`: a whole number from 0 to `u32::MAX`.

**Result:** The subfactorial !n.

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

**More detail:** The subfactorial !n counts the [derangements](https://en.wikipedia.org/wiki/Derangement) of n things: the orders in which no thing stays in its old place. For n = 4 the answer is 9. The function uses !0 = 1 and the rule !n = n x !(n-1) + (-1)^n, which adds 1 for an even n and subtracts 1 for an odd n. The result is close to n! divided by e, rounded to the nearest whole number.

**How it fits:** It is a part of [factorial](#factorial)(n), the count of all orders. [stirling1](#stirling1) counts permutations by their cycles.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `n`: the index, 0 to `u64::MAX`.

**Result:** The n-th s-gonal number.

**It fails when:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It uses the closed formula for the sum of an arithmetic series.

**More detail:** [Polygonal numbers](https://en.wikipedia.org/wiki/Polygonal_number) count the dots in a regular polygon pattern. The formula for s sides is P(s, n) = n + (s-2) n (n-1) / 2. With s = 3 you get the triangular numbers 0, 1, 3, 6, 10. With s = 4 you get the squares 0, 1, 4, 9, 16, 25. The drawing below shows both. The function halves the even factor first, so the work stays in whole numbers.

**How it fits:** Use [polygonal_index](#polygonal_index) to go from a value back to n. [pyramidal](#pyramidal) sums the layers of these numbers.

![Dot patterns for the triangular numbers 1, 3, 6, 10 and the square numbers 1, 4, 9, 16](../images/polygonal-dots.svg)

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `n`: the number of layers, 0 to `u64::MAX`. Zero layers give 0.

**Result:** The s-gonal pyramidal number.

**It fails when:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It sums the polygon layers with an exact formula.

**More detail:** A pyramid of balls has n layers, and each layer is a polygonal number. The result is the sum of P(s, 1) to P(s, n), which equals C(n+1, 2) + (s-2) C(n+1, 3). For s = 4 and n = 3 the answer is 1 + 4 + 9 = 14. See [polygonal numbers](https://en.wikipedia.org/wiki/Polygonal_number) for the layers.

**How it fits:** Each layer comes from [polygonal](#polygonal). The formula uses [binomial](#binomial) coefficients.

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `x`: the number to test, 0 to `u64::MAX`.

**Result:** `Some(n)` when x is the n-th s-gonal number, and `None` otherwise.

**It fails when:** `s` is less than 3 (invalid input).

**Method:** It solves the polygon formula for n and checks the answer.

**More detail:** The function answers the question: is x the n-th s-gonal number, and which n? It solves the quadratic equation of [polygonal](#polygonal) for n with an exact [integer square root](https://en.wikipedia.org/wiki/Integer_square_root). It then checks that the root and the division are exact. For s = 3 and x = 10, it gives `Some(4)`. For x = 11, it gives `None`. The value 0 gives `Some(0)`.

**How it fits:** It is the reverse of [polygonal](#polygonal). [fibonacci_index](#fibonacci_index) does the same job for the Fibonacci numbers.

## Partition numbers

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms, so the largest n is length minus 1. At most 417 terms fit `u64`, and at most 1459 fit `u128`.

**Result:** `out[n]` holds p(n), the number of partitions of n.

**It fails when:** A term does not fit the output type.

**Method:** It adds each part size in turn, with exact sums.

**More detail:** The [partition number](https://en.wikipedia.org/wiki/Partition_(number_theory)) p(n) counts the ways to write n as a sum of whole numbers when the order does not matter. For example, p(4) is 5: 4, 3+1, 2+2, 2+1+1 and 1+1+1+1. The function starts with [1, 0, 0, ...] and adds each part size k in turn: out[i] += out[i-k]. This is the way to count change with coins of every size. The first terms are 1, 1, 2, 3, 5, 7.

**How it fits:** For parts that must all differ, use [distinct_partitions_into](#distinct_partitions_into). [euler_transform](#euler_transform) gives the same numbers when you give it a list of ones.

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms. At most 792 terms fit `u64`, and at most 2822 fit `u128`.

**Result:** `out[n]` holds q(n), the number of partitions of n into different parts.

**It fails when:** A term does not fit the output type.

**Method:** It adds each part size in turn, in reverse order, with exact sums.

**More detail:** The number q(n) counts the ways to write n as a sum of different whole numbers, so that no part appears twice. For example, q(5) is 3: 5, 4+1 and 3+2. The function uses the same table as [partitions_into](#partitions_into), but it goes from the top down for each part size k, so each part is used at most once. See [partitions into distinct parts](https://en.wikipedia.org/wiki/Partition_(number_theory)).

**How it fits:** It is the companion of [partitions_into](#partitions_into), which allows repeated parts.

## Prime numbers

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Inputs:** `n`: any `u64` value. Numbers below 2 are not prime.

**Result:** `true` or `false`. The answer is exact for every `u64`.

**It fails when:** It never fails.

**Method:** It uses a fixed test that is correct for every `u64`. For an odd number it does the arithmetic in Montgomery form. On 64-bit primes it takes about one sixth of the time of the plain method. The answer is the same.

**More detail:** A [prime number](https://en.wikipedia.org/wiki/Prime_number) is a whole number above 1 with no divisors except 1 and itself. The function tries a list of small primes first. For larger numbers it runs a strong-probable-prime test, the [Miller-Rabin test](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test), with fixed bases. This combination gives the right answer for every `u64`, so the answer is not a guess. For example, 17 is prime and 1 is not.

**How it fits:** [next_prime](#next_prime) and [prev_prime](#prev_prime) call it in a loop. [primes_into](#primes_into) and [nth_prime](#nth_prime) use a segmented sieve to list primes.

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Inputs:** `n`: any `u64` value. The answer is above n, also when n is prime.

**Result:** The smallest prime above n.

**It fails when:** No larger prime fits `u64`. The largest `u64` prime is 18446744073709551557.

**Method:** It tests n+1, n+2 and so on until it finds a prime.

**More detail:** The function tests n+1, n+2 and so on with [is_prime](#is_prime), and it returns the first [prime](https://en.wikipedia.org/wiki/Prime_number) that it finds. The answer is above n, also when n is prime. For 7 it gives 11, and for 14 it gives 17. The largest prime in `u64` is 18446744073709551557, so a larger n gives an overflow error.

**How it fits:** Its mirror is [prev_prime](#prev_prime). To find a prime by its place in the list, use [nth_prime](#nth_prime).

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Inputs:** `n`: a `u64` value of at least 3.

**Result:** The largest prime below n.

**It fails when:** `n` is 2 or less, because no prime exists below 2 (no value).

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

**More detail:** The function tests n-1, n-2 and so on down to 2 with [is_prime](#is_prime), and it returns the first [prime](https://en.wikipedia.org/wiki/Prime_number) that it finds. For 7 it gives 5. The input 2 or less has no prime below it, so the function reports that there is no value.

**How it fits:** Its mirror is [next_prime](#next_prime).

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Inputs:** `out`: a buffer that you give. Its length is a count of primes, not a limit on their size. An empty buffer is accepted.

**Result:** `out[i]` holds the (i+1)-th prime, so `out[0]` is 2. A buffer of length 4 gives `[2, 3, 5, 7]`.

**It fails when:** It never fails.

**Method:** A segmented sieve crosses out odd multiples in fixed blocks. It uses 16 KiB of segment flags and 4 KiB of base flags on the stack, plus a few counters. No heap allocation or caller scratch buffer is needed.

**More detail:** The function writes 2, 3, 5, 7, 11 and so on into your buffer. It crosses out multiples of primes in blocks of 16,384 odd numbers. The buffer length is the number of [primes](https://en.wikipedia.org/wiki/Prime_number), not a limit on their size. A buffer of length 4 gives [2, 3, 5, 7]. This function has no error to report.

**How it fits:** For one prime by its place, use [nth_prime](#nth_prime). For the next prime after a given number, use [next_prime](#next_prime).

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Inputs:** `n`: the place, 1 to `u32::MAX`.

**Result:** The n-th prime.

**It fails when:** `n` is 0 (invalid input), or the prime does not fit `u64`.

**Method:** It counts primes with the same segmented sieve as [primes_into](#primes_into). Stack storage is fixed: 16 KiB of segment flags, 4 KiB of base flags, and a few counters. It needs no heap allocation or caller scratch buffer.

**More detail:** The function counts the [primes](https://en.wikipedia.org/wiki/Prime_number) as it walks up the numbers. The 1st prime is 2, and the 4th is 7. It crosses out multiples in fixed blocks; a very large n still needs many blocks. See the [prime-list timings](../benchmarks.md#prime-lists) for a measured example. An n of 0 is invalid, because the counting starts at 1.

**How it fits:** For a table of primes, use [primes_into](#primes_into). To jump from a size to a prime, use [next_prime](#next_prime).

## Factors and wide primes

These functions split a whole number into primes, test numbers above 64 bits for primality, and rate abc triples. Use them in number theory, in puzzles and in tests of other code. They are exact for `u64`; above 64 bits the prime test is the Baillie-PSW test, which has no known counterexample but no proof.

### `is_prime_u128`

**In plain words:** Tells you if a number up to 128 bits is prime. Use it for numbers above 64 bits.

**Inputs:** `n`: Number to test. Limits: any `u128`.

**Result:** Unit: none (dimensionless). `Composite` and `Prime` are exact. `ProbablePrime` means that the number passed the Baillie-PSW test; no composite that passes is known, but there is no proof.

**It fails when:** It never fails.

**Method:** Below 2^64 it uses the exact test of the crate. Above, it divides by small primes, then runs a strong test to base 2, a square check and a strong Lucas test with the parameters of Selfridge (the Baillie-PSW test).

### `factor`

**In plain words:** Gives the prime factors of a number with their exponents. Use it to see what a number is made of.

**Inputs:** `n`: Number to split. Limits: 1 to `u64::MAX`.; `out`: Receives the pairs (prime, exponent). Limits: 15 entries are always enough.

**Result:** Unit: none (count). The number of pairs written, in rising prime order; 1 gives 0.

**It fails when:** `n` is 0, or `out` is too short.

**Method:** It divides by small primes, then uses the rho method of Pollard with the cycle search of Brent and a prime test on each part. The start values are fixed.

### `factor_u128`

**In plain words:** Splits a number up to 128 bits into primes within a step limit. Use it for large numbers when a part may stay unsplit.

**Inputs:** `n`: Number to split. Limits: 1 to `u128::MAX`.; `max_steps`: Limit of the steps of the rho method. Limits: any `u64`.; `out`: Receives the pairs (prime, exponent). Limits: 26 entries are always enough.

**Result:** Unit: none. The count of pairs written and the part `rest` that is not split (1 when complete). Factors above 2^64 are probable primes.

**It fails when:** `n` is 0, or `out` is too short.

**Method:** It divides by small primes, tests each part with the Baillie-PSW test and splits the rest with the rho method of Pollard in the form of Brent, up to the step limit.

### `radical`

**In plain words:** Gives the product of the different primes of a number. Use it in the abc conjecture and in number theory.

**Inputs:** `n`: The number n. Limits: 1 to `u64::MAX`.

**Result:** Unit: none (dimensionless). The product of the different primes of n.

**It fails when:** `n` is 0.

**Method:** It factors n and multiplies the different primes.

### `abc_quality`

**In plain words:** Rates a triple a + b = c by how small its radical is. Use it to find good abc triples.

**Inputs:** `a`: First part. Limits: 1 or more, coprime to b.; `b`: Second part. Limits: 1 or more.; `c`: The sum. Limits: must equal a + b.

**Result:** Unit: none (dimensionless). ln c / (ln rad a + ln rad b + ln rad c), within a few ulp.

**It fails when:** A part is 0, the parts share a factor, a + b is not c, or a + b does not fit `u64`.

**Method:** It takes the logarithms of the exact radicals and divides ln c by their sum.

**When not to use this:** numbers with more than 128 bits, a proof of primality above 64 bits and cryptography. Use PARI/GP or FLINT for those.

## Divisors and multiplicative functions

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Inputs:** `n`: 1 to `u64::MAX`. totient(1) is 1.

**Result:** Euler's totient of n.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and applies the product formula.

**More detail:** [Euler's totient](https://en.wikipedia.org/wiki/Euler%27s_totient_function) counts the numbers from 1 to n that have no common factor with n. For n = 12 the answer is 4 (the numbers 1, 5, 7 and 11). The function splits n into primes. It then multiplies p^(e-1) (p-1) for each prime power p^e. The function gives 1 for n = 1.

**How it fits:** It uses the same prime split as [mobius](#mobius), [divisor_count](#divisor_count) and [omega](#omega). The reverse direction is easy: [divisor_sigma](#divisor_sigma) adds up divisors instead.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The Moebius value: -1, 0 or 1.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and looks at their powers.

**More detail:** The [Möbius function](https://en.wikipedia.org/wiki/M%C3%B6bius_function) is 0 when a square number divides n. Otherwise it is 1 for an even count of prime factors and -1 for an odd count. For n = 6 (the primes 2 and 3) the answer is 1. It is the key weight of divisor sums, as the [Möbius inversion formula](https://en.wikipedia.org/wiki/M%C3%B6bius_inversion_formula) shows.

**How it fits:** [mobius_transform](#mobius_transform) uses these values on a whole list. [omega](#omega) and [big_omega](#big_omega) count the prime factors that decide the sign.

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of divisors of n.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and multiplies the powers plus 1.

**More detail:** The function counts the [divisors](https://en.wikipedia.org/wiki/Divisor) of n, including 1 and n. If n has the prime powers p^e, the count is the product of (e+1). For n = 12 = 2^2 x 3 the product is 3 x 2 = 6, for the divisors 1, 2, 3, 4, 6 and 12. This is the [divisor function](https://en.wikipedia.org/wiki/Divisor_function) with k = 0.

**How it fits:** [divisor_sigma](#divisor_sigma) with k = 0 gives the same value. [omega](#omega) counts the different primes only.

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Inputs:** `k`: the power, 0 to `u32::MAX`. `n`: 1 to `u64::MAX`.

**Result:** The sum of d to the power k, over all divisors d of n.

**It fails when:** `n` is 0 (invalid input). Or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It splits n into prime factors and multiplies the sum for each prime.

**More detail:** This is the [divisor function](https://en.wikipedia.org/wiki/Divisor_function) sigma_k(n): the sum of d^k over all divisors d of n. With k = 1 it adds the divisors, so sigma(12) = 1 + 2 + 3 + 4 + 6 + 12 = 28. With k = 0 it counts them. The function multiplies one factor 1 + p^k + p^2k + ... + p^ek for each prime power p^e of n, with checked arithmetic. A number n is [perfect](https://en.wikipedia.org/wiki/Perfect_number) when sigma(n) = 2n.

**How it fits:** [divisor_count](#divisor_count) is the case k = 0 for a `u64` result. [inverse_mobius_transform](#inverse_mobius_transform) sums over divisors of every place of a list.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of different prime factors.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and counts them once each.

**More detail:** The function counts the different primes in the [prime factorization](https://en.wikipedia.org/wiki/Integer_factorization) of n, and it ignores repeats. For n = 12 = 2 x 2 x 3 the answer is 2. It gives 0 for n = 1. It is the function written with a small omega in the [prime omega functions](https://en.wikipedia.org/wiki/Prime_omega_function).

**How it fits:** [big_omega](#big_omega) counts the repeats too. [mobius](#mobius) is 0 when a prime repeats.

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of prime factors with repeats.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and adds the powers.

**More detail:** The function counts all prime factors of n, with repeats, so it adds the powers. For n = 12 = 2 x 2 x 3 the answer is 3. This is the capital omega of the [prime omega functions](https://en.wikipedia.org/wiki/Prime_omega_function). It gives 0 for n = 1.

**How it fits:** [omega](#omega) counts each prime once. [mobius](#mobius) uses the parity of this count when no prime repeats.

## Transforms of sequences

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Inputs:** `a`: the input terms, at most 128 whole numbers (`i128`). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the transformed terms.

**It fails when:** `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit `i128`.

**Method:** It sums each term with its binomial weight, with checked arithmetic.

**More detail:** The [binomial transform](https://en.wikipedia.org/wiki/Binomial_transform) makes b(n) = sum over k of C(n, k) a(k). For a list of ones it gives the powers of 2: [1, 1, 1, 1] becomes [1, 2, 4, 8]. The function adds each term with its binomial weight, in a fixed order, and it uses checked arithmetic. It refuses more than 128 terms, because C(n, k) must fit `i128`. The first step that overflows gives an error, also when the exact end result would fit.

**How it fits:** [inverse_binomial_transform](#inverse_binomial_transform) undoes it. The weights come from [binomial](#binomial).

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Inputs:** `a`: the input terms, at most 128 whole numbers (`i128`). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the original terms.

**It fails when:** `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit `i128`.

**Method:** It sums each term with its binomial weight and an alternating sign.

**More detail:** This function reverses the [binomial transform](https://en.wikipedia.org/wiki/Binomial_transform). It uses the sum over k of (-1)^(n-k) C(n, k) b(k), so the sign alternates. [1, 2, 4, 8] becomes [1, 1, 1, 1]. The same limit of 128 terms and the same checked arithmetic apply.

**How it fits:** Apply it to the output of [binomial_transform](#binomial_transform) to get the first list back.

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Inputs:** `a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the transformed terms.

**It fails when:** `out` is shorter than `a` (invalid input), or a value does not fit `i128`.

**Method:** It sums each term with the Moebius value of the quotient.

**More detail:** The function makes b(n) = sum over the divisors d of n of mu(n/d) a(d), where mu is the [mobius](#mobius) function. Places count from 1. For a(n) = sigma(n), the list [1, 3, 4, 7, 6, 12], the result is [1, 2, 3, 4, 5, 6]. This is the [Möbius inversion](https://en.wikipedia.org/wiki/M%C3%B6bius_inversion_formula) of a sum over divisors.

**How it fits:** [inverse_mobius_transform](#inverse_mobius_transform) undoes it. See [divisor_sigma](#divisor_sigma) for the sums that it inverts.

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Inputs:** `a`: the input terms, indexed from 1. `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the summed terms.

**It fails when:** `out` is shorter than `a` (invalid input), or a value does not fit `i128`.

**Method:** It adds the terms at every divisor of each place.

**More detail:** The function makes b(n) = sum of a(d) over every divisor d of n, with places counted from 1. For a list of ones, [1, 1, 1, 1, 1, 1] gives [1, 2, 2, 3, 2, 4], the count of divisors of 1 to 6. It is the opposite of the [Möbius transform](https://en.wikipedia.org/wiki/M%C3%B6bius_inversion_formula).

**How it fits:** Apply [mobius_transform](#mobius_transform) to the result to get the first list back. [divisor_count](#divisor_count) gives one of these values alone.

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Inputs:** `a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer at least as long as `a`. `work`: a scratch buffer at least as long as `a`.

**Result:** `out[0]` holds the first output term (index 1).

**It fails when:** `out` or `work` is shorter than `a` (invalid input), or a value does not fit `i128`.

**Method:** It builds the output with a sum over divisors and an exact division.

**More detail:** The [Euler transform](https://en.wikipedia.org/wiki/Euler_transform) follows from the product (1 - x^k)^(-a(k)) taken over all k. If a(k) is the number of kinds of parts of size k, then b(n) is the number of ways to build the total n from such parts. For a list of ones, [1, 1, 1, 1] gives [1, 2, 3, 5], the partition numbers p(1) to p(4). The function first forms sums over divisors, then solves for each b(n) with an exact division. Places count from 1.

**How it fits:** [inverse_euler_transform](#inverse_euler_transform) undoes it. [partitions_into](#partitions_into) gives the same partition numbers with no input list.

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Inputs:** `b`: the input terms, indexed from 1. `out`: a buffer at least as long as `b`. `work`: a scratch buffer at least as long as `b`.

**Result:** `out[0]` holds the first recovered term (index 1).

**It fails when:** `out` or `work` is shorter than `b` (invalid input), or a value does not fit `i128`.

**Method:** It solves for each term in turn with exact arithmetic.

**More detail:** This function reverses the [Euler transform](https://en.wikipedia.org/wiki/Euler_transform). From the counts b(n) of the whole, it finds the number of kinds a(k) of each part size. [1, 2, 3, 5] gives back [1, 1, 1, 1]. It solves for each term in turn with exact arithmetic and a [Möbius inversion](https://en.wikipedia.org/wiki/M%C3%B6bius_inversion_formula) step.

**How it fits:** Apply it to the output of [euler_transform](#euler_transform). [mobius_transform](#mobius_transform) is a related step over divisors.

## Recurrences

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Inputs:** `seq`: the terms, each from 0 up to below `p`. `p`: a prime from 2 to `u64::MAX`. `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 2 times the length of `seq`, plus 2.

**Result:** The length L of the rule. The first L places of `out` hold its coefficients.

**It fails when:** `p` is not prime, a term is `p` or more, or a buffer is too short (invalid input).

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

**More detail:** The [Berlekamp-Massey algorithm](https://en.wikipedia.org/wiki/Berlekamp%E2%80%93Massey_algorithm) finds the shortest rule a(i) = c1 a(i-1) + ... + cL a(i-L), taken modulo p, that makes your list. Here p must be prime, so that the numbers form a [finite field](https://en.wikipedia.org/wiki/Finite_field). For the list 0, 1, 1, 2, 3, 5 with p = 101 it gives L = 2 and the coefficients [1, 1]: this is the Fibonacci rule. The coefficients are unique when 2L is at most the number of terms.

**How it fits:** [guess_linear_recurrence](#guess_linear_recurrence) uses it to guess a rule with whole-number coefficients. [linear_recurrence_nth_mod](#linear_recurrence_nth_mod) can then give far-away terms.

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Inputs:** `seq`: the terms (`i128`). `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 5 times the length of `seq`, plus 2.

**Result:** `Some(L)` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `None` when no such rule exists.

**It fails when:** `out` or `work` is too short (invalid input), or a step of the check does not fit `i128`.

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

**More detail:** From the first terms of a list, the function looks for a rule with whole-number coefficients. It runs [berlekamp_massey](#berlekamp_massey) for the two primes 2^61-1 and 2^31-1, and it joins the two answers with the [Chinese remainder theorem](https://en.wikipedia.org/wiki/Chinese_remainder_theorem). It then checks the rule exactly against every term. For 0, 1, 1, 2, 3, 5, 8, 13 it finds L = 2 with the coefficients [1, 1]. It returns `None` when no such rule exists, for example for a rule with fractions.

**How it fits:** It builds on [berlekamp_massey](#berlekamp_massey). Use [linear_recurrence_nth](#linear_recurrence_nth) to get more terms from the rule that it finds.

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Inputs:** `coeffs`: the coefficients, at least 1, with the one for the previous term first. `init`: the first terms, as many as `coeffs`. `n`: the index, from 0. `work`: a scratch buffer at least as long as `coeffs`. It takes n steps, so a very large n is slow.

**Result:** The exact term a(n) as an `i128`.

**It fails when:** `coeffs` is empty, `init` has another length, `work` is too short, or a step does not fit `i128`.

**Method:** It runs the rule n times with checked arithmetic.

**More detail:** A [linear recurrence](https://en.wikipedia.org/wiki/Constant-recursive_sequence) gives each term as a sum of the L terms before it, each times a fixed coefficient. The function keeps a ring of the last L terms and runs the rule up to n. For the Fibonacci rule with coefficients [1, 1] and start terms [0, 1], the term at n = 10 is 55. Every product and sum is checked, and the first overflow gives an error, also when the exact term would fit. Because it takes n steps, n = 10^12 is too slow.

**How it fits:** For a huge n, use [linear_recurrence_nth_mod](#linear_recurrence_nth_mod). To find the coefficients from the terms, use [guess_linear_recurrence](#guess_linear_recurrence).

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Inputs:** `coeffs`: the coefficients, each below `p`. `init`: the first terms, each below `p`, as many as `coeffs`. `n`: the index, from 0. `p`: the modulus, 2 or more. `work`: a scratch buffer of at least 4 times the length of `coeffs`.

**Result:** The term a(n) modulo `p`.

**It fails when:** `p` is less than 2, `coeffs` is empty or has a value of `p` or more, `init` has another length or a value of `p` or more, or `work` is too short.

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

**More detail:** The function gives a(n) modulo p, also for a huge n, in about log n rounds of work. It uses Fiduccia's method: a(n) is a sum of start terms with the weights from x^n reduced by the rule's characteristic polynomial. It finds x^n with [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring). The modulus p need not be prime. For the Fibonacci rule, n = 10 and p = 1000000007 the result is 55.

**How it fits:** [linear_recurrence_nth](#linear_recurrence_nth) gives the exact term for a small n. The coefficients can come from [berlekamp_massey](#berlekamp_massey).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
