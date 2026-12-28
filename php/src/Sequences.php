<?php

declare(strict_types=1);

namespace RiceMath\Sequences;

use FFI;
use FFI\CData;

/**
 * Exact integer sequences and number theory, over the C library.
 *
 * A u64 result is an int, or decimal text when it is above PHP_INT_MAX. A 128-bit result is
 * decimal text. A u64 or 128-bit argument is an int or decimal text. All methods are static.
 */
final class Sequences
{
    private const NAMED_LAST = 200;

    private function __construct()
    {
    }

    // ---- helpers ----

    /**
     * Call a C function; the error detail is added at the end. Throw on a code that is not zero.
     *
     * @param array<int, mixed> $args the arguments before the error detail
     */
    private static function finish(string $fn, array $args): void
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmSequencesErrorDetail[1]');
        $args[] = $detail;
        $code = $ffi->$fn(...$args);
        if ($code !== 0) {
            throw SequencesException::fromDetail($code, $detail[0]);
        }
    }

    /**
     * Call a C function with one output of the given C type and return the output array.
     *
     * @param array<int, mixed> $args the arguments before the output
     */
    private static function out(string $fn, array $args, string $type): CData
    {
        $out = Library::ffi()->new($type . '[1]', true, true);
        $args[] = $out;
        self::finish($fn, $args);
        return $out;
    }

    /**
     * Call a C function with a u64 output.
     *
     * @param array<int, mixed> $args
     */
    private static function u64Out(string $fn, array $args): int|string
    {
        $out = self::out($fn, $args, 'uint64_t');
        return Convert::fromU64($out[0]);
    }

    /**
     * Call a C function with an unsigned 128-bit output.
     *
     * @param array<int, mixed> $args
     */
    private static function u128Out(string $fn, array $args): string
    {
        $out = self::out($fn, $args, 'rm_sequences_u128');
        return Convert::read128($out, 0, false);
    }

    /**
     * Call a C function with a u32 output.
     *
     * @param array<int, mixed> $args
     */
    private static function u32Out(string $fn, array $args): int
    {
        $out = self::out($fn, $args, 'uint32_t');
        return $out[0];
    }

    private static function workLen(int $n): int
    {
        return 2 * (min($n, self::NAMED_LAST) + 1);
    }

    /**
     * Read a list of 128-bit numbers.
     *
     * @return list<string>
     */
    private static function list128(CData $array, int $count, bool $signed): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = Convert::read128($array, $i, $signed);
        }
        return $list;
    }

    /**
     * Read a list of u64 numbers.
     *
     * @return list<int|string>
     */
    private static function list64(CData $array, int $count): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = Convert::fromU64($array[$i]);
        }
        return $list;
    }

    // ---- version ----

    /** Return the version text of the core library. */
    public static function version(): string
    {
        return FFI::string(Library::ffi()->rm_sequences_version());
    }

    // ---- divisors and multiplicative functions ----

    /** Return the Euler totient of n. */
    public static function totient(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_totient', [Convert::u64($n, 'n')]);
    }

    /** Return the Moebius sign of n: -1, 0 or 1. */
    public static function mobius(int|string $n): int
    {
        $out = self::out('rm_sequences_mobius', [Convert::u64($n, 'n')], 'int8_t');
        return $out[0];
    }

    /** Return the number of positive divisors of n. */
    public static function divisorCount(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_divisor_count', [Convert::u64($n, 'n')]);
    }

    /** Return the sum of the k-th powers of the positive divisors of n. */
    public static function divisorSigma(int|string $k, int|string $n): int|string
    {
        return self::u64Out('rm_sequences_divisor_sigma', [Convert::u32($k, 'k'), Convert::u64($n, 'n')]);
    }

    /** Return the number of distinct prime factors of n. */
    public static function omega(int|string $n): int
    {
        return self::u32Out('rm_sequences_omega', [Convert::u64($n, 'n')]);
    }

    /** Return the number of prime factors of n, with multiplicity. */
    public static function bigOmega(int|string $n): int
    {
        return self::u32Out('rm_sequences_big_omega', [Convert::u64($n, 'n')]);
    }

    // ---- counting numbers ----

    /** Return the binomial coefficient C(n, k). */
    public static function binomial(int|string $n, int|string $k): int|string
    {
        return self::u64Out('rm_sequences_binomial', [Convert::u64($n, 'n'), Convert::u64($k, 'k')]);
    }

    /** Return the Catalan number C(n). */
    public static function catalan(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_catalan', [Convert::u32($n, 'n')]);
    }

    /** Return the Bell number B(n). */
    public static function bell(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_bell', [Convert::u32($n, 'n')]);
    }

    /** Return the Stirling number of the second kind. */
    public static function stirling2(int|string $n, int|string $k): int|string
    {
        return self::u64Out('rm_sequences_stirling2', [Convert::u32($n, 'n'), Convert::u32($k, 'k')]);
    }

    /** Return the unsigned Stirling number of the first kind. */
    public static function stirling1(int|string $n, int|string $k): int|string
    {
        return self::u64Out('rm_sequences_stirling1', [Convert::u32($n, 'n'), Convert::u32($k, 'k')]);
    }

    /** Return the Motzkin number, checked in 64 bits. */
    public static function motzkin(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_motzkin', [Convert::u32($n, 'n')]);
    }

    /** Return the Motzkin number, checked in 128 bits, as decimal text. */
    public static function motzkinU128(int|string $n): string
    {
        return self::u128Out('rm_sequences_motzkin_u128', [Convert::u32($n, 'n')]);
    }

    /** Return the large Schroeder number, checked in 64 bits. */
    public static function schroederLarge(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_schroeder_large', [Convert::u32($n, 'n')]);
    }

    /** Return the large Schroeder number, checked in 128 bits, as decimal text. */
    public static function schroederLargeU128(int|string $n): string
    {
        return self::u128Out('rm_sequences_schroeder_large_u128', [Convert::u32($n, 'n')]);
    }

    /** Return the small Schroeder number, checked in 64 bits. */
    public static function schroederSmall(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_schroeder_small', [Convert::u32($n, 'n')]);
    }

    /** Return the small Schroeder number, checked in 128 bits, as decimal text. */
    public static function schroederSmallU128(int|string $n): string
    {
        return self::u128Out('rm_sequences_schroeder_small_u128', [Convert::u32($n, 'n')]);
    }

    /** Return the number of 128-bit work entries that zigzag needs for index n. */
    public static function zigzagWorkLen(int|string $n): int
    {
        $out = self::out('rm_sequences_zigzag_work_len', [Convert::u32($n, 'n')], 'size_t');
        return $out[0];
    }

    /** Return the zigzag (Euler up/down) number, checked in 64 bits. */
    public static function zigzag(int|string $n): int|string
    {
        $index = Convert::u32($n, 'n');
        $len = self::workLen($index);
        $work = Convert::buffer128(Library::ffi(), $len, false);
        return self::u64Out('rm_sequences_zigzag', [$index, $work, $len]);
    }

    /** Return the zigzag (Euler up/down) number, checked in 128 bits, as decimal text. */
    public static function zigzagU128(int|string $n): string
    {
        $index = Convert::u32($n, 'n');
        $len = self::workLen($index);
        $work = Convert::buffer128(Library::ffi(), $len, false);
        return self::u128Out('rm_sequences_zigzag_u128', [$index, $work, $len]);
    }

    /** Return the Bernoulli number B(n) as a fraction in lowest terms. */
    public static function bernoulli(int|string $n): Fraction
    {
        $ffi = Library::ffi();
        $index = Convert::u32($n, 'n');
        $len = self::workLen($index);
        $work = Convert::buffer128($ffi, $len, false);
        $num = Convert::buffer128($ffi, 1, true);
        $den = Convert::buffer128($ffi, 1, false);
        self::finish('rm_sequences_bernoulli', [$index, $work, $len, $num, $den]);
        return new Fraction(Convert::read128($num, 0, true), Convert::read128($den, 0, false));
    }

    /** Return the Genocchi number G(n), checked in 128 bits (signed), as decimal text. */
    public static function genocchi(int|string $n): string
    {
        $index = Convert::u32($n, 'n');
        $len = self::workLen($index);
        $work = Convert::buffer128(Library::ffi(), $len, false);
        $out = self::out('rm_sequences_genocchi', [$index, $work, $len], 'rm_sequences_i128');
        return Convert::read128($out, 0, true);
    }

    /** Return the number of u64 work entries that primeCount needs for x. */
    public static function primeCountWorkLen(int|string $x): int
    {
        $out = self::out('rm_sequences_prime_count_work_len', [Convert::u64($x, 'x')], 'size_t');
        return $out[0];
    }

    /** Return the number of primes at most x. */
    public static function primeCount(int|string $x): int|string
    {
        $value = Convert::u64($x, 'x');
        $len = self::primeCountWorkLen($x);
        $work = Library::ffi()->new('uint64_t[' . max(1, $len) . ']', true, true);
        return self::u64Out('rm_sequences_prime_count', [$value, $work, $len]);
    }

    // ---- factorials, figurate numbers ----

    /** Return n!. */
    public static function factorial(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_factorial', [Convert::u32($n, 'n')]);
    }

    /** Return the double factorial n!!. */
    public static function doubleFactorial(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_double_factorial', [Convert::u32($n, 'n')]);
    }

    /** Return the subfactorial !n. */
    public static function subfactorial(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_subfactorial', [Convert::u32($n, 'n')]);
    }

    /** Return the n-th s-gonal number. */
    public static function polygonal(int|string $s, int|string $n): int|string
    {
        return self::u64Out('rm_sequences_polygonal', [Convert::u32($s, 's'), Convert::u64($n, 'n')]);
    }

    /** Return the n-th s-gonal pyramidal number. */
    public static function pyramidal(int|string $s, int|string $n): int|string
    {
        return self::u64Out('rm_sequences_pyramidal', [Convert::u32($s, 's'), Convert::u64($n, 'n')]);
    }

    /** Return the index of x among the s-gonal numbers, or null when x is not one. */
    public static function polygonalIndex(int|string $s, int|string $x): int|string|null
    {
        $ffi = Library::ffi();
        $out = $ffi->new('uint64_t[1]', true, true);
        $found = $ffi->new('int32_t[1]', true, true);
        self::finish('rm_sequences_polygonal_index', [Convert::u32($s, 's'), Convert::u64($x, 'x'), $out, $found]);
        return $found[0] === 0 ? null : Convert::fromU64($out[0]);
    }

    // ---- Fibonacci and Lucas ----

    /** Return the Fibonacci number F(n). */
    public static function fibonacci(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_fibonacci', [Convert::u32($n, 'n')]);
    }

    /** Return the Lucas number L(n). */
    public static function lucas(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_lucas', [Convert::u32($n, 'n')]);
    }

    /**
     * Return the first count Fibonacci numbers.
     *
     * @return list<int|string>
     */
    public static function fibonacciInto(int $count): array
    {
        return self::fill('rm_sequences_fibonacci_into', $count);
    }

    /**
     * Return the first count partition numbers.
     *
     * @return list<int|string>
     */
    public static function partitionsInto(int $count): array
    {
        return self::fill('rm_sequences_partitions_into', $count);
    }

    /**
     * Return the first count numbers of partitions into different parts.
     *
     * @return list<int|string>
     */
    public static function distinctPartitionsInto(int $count): array
    {
        return self::fill('rm_sequences_distinct_partitions_into', $count);
    }

    /**
     * Return the first count primes.
     *
     * @return list<int|string>
     */
    public static function primesInto(int $count): array
    {
        return self::fill('rm_sequences_primes_into', $count);
    }

    /**
     * Fill a buffer of u64 numbers with a C function and read it.
     *
     * @return list<int|string>
     */
    private static function fill(string $fn, int $count): array
    {
        $len = Convert::length($count, 'count');
        $out = Library::ffi()->new('uint64_t[' . max(1, $len) . ']', true, true);
        self::finish($fn, [$out, $len]);
        return self::list64($out, $len);
    }

    /** Return the index of x among the Fibonacci numbers, or null when x is not one. */
    public static function fibonacciIndex(int|string $x): ?int
    {
        $ffi = Library::ffi();
        $out = $ffi->new('uint32_t[1]', true, true);
        $found = $ffi->new('int32_t[1]', true, true);
        self::finish('rm_sequences_fibonacci_index', [Convert::value128($ffi, $x, 'x'), $out, $found]);
        return $found[0] === 0 ? null : $out[0];
    }

    // ---- primes ----

    /** Tell if n is prime. */
    public static function isPrime(int|string $n): bool
    {
        $out = self::out('rm_sequences_is_prime', [Convert::u64($n, 'n')], 'int32_t');
        return $out[0] !== 0;
    }

    /** Return the smallest prime above n. */
    public static function nextPrime(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_next_prime', [Convert::u64($n, 'n')]);
    }

    /** Return the largest prime below n. */
    public static function prevPrime(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_prev_prime', [Convert::u64($n, 'n')]);
    }

    /** Return the prime at the one-based index n. */
    public static function nthPrime(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_nth_prime', [Convert::u32($n, 'n')]);
    }

    /** Test a 128-bit number: "composite" and "prime" are exact, "probable prime" is Baillie-PSW. */
    public static function isPrimeU128(int|string $n): string
    {
        $out = self::out('rm_sequences_is_prime_u128', [Convert::value128(Library::ffi(), $n, 'n')], 'int32_t');
        return match ($out[0]) {
            0 => 'composite',
            1 => 'prime',
            default => 'probable prime',
        };
    }

    /**
     * Return the prime factors of n, in ascending order.
     *
     * @return list<Factor>
     */
    public static function factor(int|string $n): array
    {
        $ffi = Library::ffi();
        $primes = $ffi->new('uint64_t[15]', true, true);
        $exponents = $ffi->new('uint32_t[15]', true, true);
        $written = $ffi->new('size_t[1]', true, true);
        self::finish('rm_sequences_factor', [Convert::u64($n, 'n'), $primes, $exponents, 15, $written]);
        $list = [];
        for ($i = 0; $i < $written[0]; $i++) {
            $list[] = new Factor(Convert::fromU64($primes[$i]), $exponents[$i]);
        }
        return $list;
    }

    /** Return the prime factors of a 128-bit n found within maxSteps rho steps, and the rest. */
    public static function factorU128(int|string $n, int|string $maxSteps = 1000000): Factorization
    {
        $ffi = Library::ffi();
        $primes = Convert::buffer128($ffi, 40, false);
        $exponents = $ffi->new('uint32_t[40]', true, true);
        $written = $ffi->new('size_t[1]', true, true);
        $rest = Convert::buffer128($ffi, 1, false);
        self::finish('rm_sequences_factor_u128', [
            Convert::value128($ffi, $n, 'n'),
            Convert::u64($maxSteps, 'maxSteps'),
            $primes,
            $exponents,
            40,
            $written,
            $rest,
        ]);
        $list = [];
        for ($i = 0; $i < $written[0]; $i++) {
            $list[] = new Factor(Convert::read128($primes, $i, false), $exponents[$i]);
        }
        return new Factorization($list, Convert::read128($rest, 0, false));
    }

    /** Return the radical of n: the product of its distinct primes. */
    public static function radical(int|string $n): int|string
    {
        return self::u64Out('rm_sequences_radical', [Convert::u64($n, 'n')]);
    }

    /** Return the quality of the abc triple, ln(c) / ln(radical(a b c)). */
    public static function abcQuality(int|string $a, int|string $b, int|string $c): float
    {
        $out = self::out(
            'rm_sequences_abc_quality',
            [Convert::u64($a, 'a'), Convert::u64($b, 'b'), Convert::u64($c, 'c')],
            'double'
        );
        return $out[0];
    }

    // ---- transforms ----

    /**
     * Run a transform of 128-bit signed numbers; the output has as many terms as the input.
     *
     * @param array<int, int|string> $a
     * @return list<string>
     */
    private static function transform(string $fn, array $a, ?int $outLen, ?int $workLen = null): array
    {
        $ffi = Library::ffi();
        $count = count($a);
        $outLen = Convert::length($outLen ?? $count, 'outLen');
        $in = Convert::array128($ffi, $a, true, 'a');
        $out = Convert::buffer128($ffi, $outLen, true);
        $args = [$in, $count, $out, $outLen];
        if ($workLen !== null) {
            $workLen = Convert::length($workLen, 'workLen');
            $args[] = Convert::buffer128($ffi, $workLen, true);
            $args[] = $workLen;
        }
        self::finish($fn, $args);
        return self::list128($out, $count, true);
    }

    /**
     * Return the binomial transform of a.
     *
     * @param array<int, int|string> $a
     * @return list<string>
     */
    public static function binomialTransform(array $a, ?int $outLen = null): array
    {
        return self::transform('rm_sequences_binomial_transform', $a, $outLen);
    }

    /**
     * Return the inverse binomial transform of a.
     *
     * @param array<int, int|string> $a
     * @return list<string>
     */
    public static function inverseBinomialTransform(array $a, ?int $outLen = null): array
    {
        return self::transform('rm_sequences_inverse_binomial_transform', $a, $outLen);
    }

    /**
     * Return the Moebius transform of a.
     *
     * @param array<int, int|string> $a
     * @return list<string>
     */
    public static function mobiusTransform(array $a, ?int $outLen = null): array
    {
        return self::transform('rm_sequences_mobius_transform', $a, $outLen);
    }

    /**
     * Return the inverse Moebius transform of a.
     *
     * @param array<int, int|string> $a
     * @return list<string>
     */
    public static function inverseMobiusTransform(array $a, ?int $outLen = null): array
    {
        return self::transform('rm_sequences_inverse_mobius_transform', $a, $outLen);
    }

    /**
     * Return the Euler transform of a.
     *
     * @param array<int, int|string> $a
     * @return list<string>
     */
    public static function eulerTransform(array $a, ?int $outLen = null, ?int $workLen = null): array
    {
        return self::transform('rm_sequences_euler_transform', $a, $outLen, $workLen ?? count($a));
    }

    /**
     * Return the inverse Euler transform of a.
     *
     * @param array<int, int|string> $a
     * @return list<string>
     */
    public static function inverseEulerTransform(array $a, ?int $outLen = null, ?int $workLen = null): array
    {
        return self::transform('rm_sequences_inverse_euler_transform', $a, $outLen, $workLen ?? count($a));
    }

    // ---- recurrences ----

    /**
     * Return the shortest recurrence of seq over GF(p).
     *
     * @param array<int, int|string> $seq
     * @return list<int|string>
     */
    public static function berlekampMassey(array $seq, int|string $p, ?int $outLen = null, ?int $workLen = null): array
    {
        $ffi = Library::ffi();
        $count = count($seq);
        $outLen = Convert::length($outLen ?? $count, 'outLen');
        $workLen = Convert::length($workLen ?? (2 * $count + 2), 'workLen');
        $in = Convert::array64($ffi, $seq, 'seq');
        $out = $ffi->new('uint64_t[' . max(1, $outLen) . ']', true, true);
        $work = $ffi->new('uint64_t[' . max(1, $workLen) . ']', true, true);
        $written = $ffi->new('size_t[1]', true, true);
        self::finish('rm_sequences_berlekamp_massey', [
            $in, $count, Convert::u64($p, 'p'), $out, $outLen, $work, $workLen, $written,
        ]);
        return self::list64($out, $written[0]);
    }

    /**
     * Return the shortest integer linear recurrence of seq, or null when there is none.
     *
     * @param array<int, int|string> $seq
     * @return list<string>|null
     */
    public static function guessLinearRecurrence(array $seq, ?int $outLen = null, ?int $workLen = null): ?array
    {
        $ffi = Library::ffi();
        $count = count($seq);
        $outLen = Convert::length($outLen ?? $count, 'outLen');
        $workLen = Convert::length($workLen ?? (5 * $count + 2), 'workLen');
        $in = Convert::array128($ffi, $seq, true, 'seq');
        $out = Convert::buffer128($ffi, $outLen, true);
        $work = $ffi->new('uint64_t[' . max(1, $workLen) . ']', true, true);
        $written = $ffi->new('size_t[1]', true, true);
        $found = $ffi->new('int32_t[1]', true, true);
        self::finish('rm_sequences_guess_linear_recurrence', [
            $in, $count, $out, $outLen, $work, $workLen, $written, $found,
        ]);
        return $found[0] === 0 ? null : self::list128($out, $written[0], true);
    }

    /**
     * Return term n of a linear recurrence, as decimal text.
     *
     * @param array<int, int|string> $coeffs
     * @param array<int, int|string> $init
     */
    public static function linearRecurrenceNth(array $coeffs, array $init, int|string $n, ?int $workLen = null): string
    {
        $ffi = Library::ffi();
        $workLen = Convert::length($workLen ?? count($coeffs), 'workLen');
        $c = Convert::array128($ffi, $coeffs, true, 'coeffs');
        $i = Convert::array128($ffi, $init, true, 'init');
        $work = Convert::buffer128($ffi, $workLen, true);
        $out = self::out('rm_sequences_linear_recurrence_nth', [
            $c, count($coeffs), $i, count($init), Convert::u64($n, 'n'), $work, $workLen,
        ], 'rm_sequences_i128');
        return Convert::read128($out, 0, true);
    }

    /**
     * Return term n of a linear recurrence modulo p.
     *
     * @param array<int, int|string> $coeffs
     * @param array<int, int|string> $init
     */
    public static function linearRecurrenceNthMod(
        array $coeffs,
        array $init,
        int|string $n,
        int|string $p,
        ?int $workLen = null
    ): int|string {
        $ffi = Library::ffi();
        $workLen = Convert::length($workLen ?? (4 * count($coeffs)), 'workLen');
        $c = Convert::array64($ffi, $coeffs, 'coeffs');
        $i = Convert::array64($ffi, $init, 'init');
        $work = $ffi->new('uint64_t[' . max(1, $workLen) . ']', true, true);
        return self::u64Out('rm_sequences_linear_recurrence_nth_mod', [
            $c, count($coeffs), $i, count($init), Convert::u64($n, 'n'), Convert::u64($p, 'p'), $work, $workLen,
        ]);
    }
}
