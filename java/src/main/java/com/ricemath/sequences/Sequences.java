package com.ricemath.sequences;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.math.BigInteger;
import java.util.List;
import java.util.ArrayList;
import java.util.Optional;
import java.util.OptionalInt;
import java.util.OptionalLong;

/**
 * The exact sequence functions. Every method is static and safe to call from many threads.
 * A {@code long} result or argument that the C library reads as unsigned 64-bit is documented as
 * unsigned: use {@link Long#toUnsignedString(long)} to print it. An {@code int} that the C library
 * reads as unsigned 32-bit is documented the same way. A 128-bit integer is a {@link BigInteger}.
 * Every error is a {@link SequencesException}.
 */
public final class Sequences {
    private Sequences() {
    }

    private static MemorySegment run(Arena a, String fn, String sig, Object... in) {
        MemorySegment out = a.allocate(16, 16);
        Object[] args = java.util.Arrays.copyOf(in, in.length + 1);
        args[in.length] = out;
        Native.call(a, fn, sig + "P", args);
        return out;
    }

    private static long u64(String fn, String sig, Object... in) {
        try (Arena a = Arena.ofConfined()) {
            return run(a, fn, sig, in).get(ValueLayout.JAVA_LONG, 0);
        }
    }

    private static int u32(String fn, String sig, Object... in) {
        try (Arena a = Arena.ofConfined()) {
            return run(a, fn, sig, in).get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Returns the version text of the core crate.
     *
     * @return the version text of the core crate
     */
    public static String version() {
        return Native.version();
    }

    /** The C primality result; a probable prime is not a proof of primality. */
    public enum PrimeTest {
        /** Definitely composite. */
        COMPOSITE,
        /** Proven prime. */
        PRIME,
        /** Passed the probable-prime test without a proof. */
        PROBABLE_PRIME
    }

    /**
     * One distinct prime and its multiplicity, in ascending prime order.
     * @param prime the unsigned prime, represented exactly
     * @param exponent its positive multiplicity
     */
    public record PrimeFactor(BigInteger prime, int exponent) { }

    /**
     * A bounded factorization, including the part that has not been split.
     * @param factors the factors found, in ascending order
     * @param rest the unsplit part; one means the factorization is complete
     */
    public record Factorization(List<PrimeFactor> factors, BigInteger rest) {
        /**
         * Copies the factor list to keep the result immutable.
         * @param factors the factors found
         * @param rest the unsplit part
         */
        public Factorization {
            factors = List.copyOf(factors);
        }
    }

    /**
     * Returns the number of unsigned 64-bit work entries needed to count primes up to x.
     * @param x the unsigned upper bound
     * @return the work length, which fits a positive Java long
     */
    public static long primeCountWorkLen(long x) {
        return u64("rm_sequences_prime_count_work_len", "J", x);
    }

    /**
     * Counts primes at most x, allocating the required native work buffer.
     * @param x the unsigned upper bound
     * @return the count, unsigned
     * @throws OutOfMemoryError when the native work buffer cannot be allocated
     */
    public static long primeCount(long x) {
        return primeCount(x, primeCountWorkLen(x));
    }

    /**
     * Counts primes at most x with an explicit native work capacity.
     * @param x the unsigned upper bound
     * @param workLen the nonnegative number of unsigned 64-bit work entries
     * @return the count, unsigned
     * @throws IllegalArgumentException when workLen is negative
     * @throws SequencesException when the work buffer is too short
     * @throws OutOfMemoryError when the native work buffer cannot be allocated
     */
    public static long primeCount(long x, long workLen) {
        if (workLen < 0) {
            throw new IllegalArgumentException("workLen must be nonnegative");
        }
        try (Arena a = Arena.ofConfined()) {
            return run(a, "rm_sequences_prime_count", "JPJ", x,
                    Native.buffer64(a, workLen), workLen).get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Tests an unsigned 128-bit integer, preserving all three C outcomes.
     * @param n the integer from zero through 2^128 - 1
     * @return the primality classification
     * @throws SequencesException when n is outside the unsigned 128-bit range
     */
    public static PrimeTest isPrimeU128(BigInteger n) {
        try (Arena a = Arena.ofConfined()) {
            int code = run(a, "rm_sequences_is_prime_u128", "Q", Native.u128Value(a, n))
                    .get(ValueLayout.JAVA_INT, 0);
            return switch (code) {
                case 0 -> PrimeTest.COMPOSITE;
                case 1 -> PrimeTest.PRIME;
                case 2 -> PrimeTest.PROBABLE_PRIME;
                default -> throw new IllegalStateException("unknown primality result " + code);
            };
        }
    }

    /**
     * Factors an unsigned 64-bit integer into distinct primes and multiplicities.
     * @param n the unsigned integer, at least one
     * @return the factors in ascending order; empty for one
     * @throws SequencesException when n is zero
     */
    public static List<PrimeFactor> factor(long n) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment primes = Native.buffer64(a, 15);
            MemorySegment exponents = a.allocate(15L * 4, 4);
            MemorySegment count = run(a, "rm_sequences_factor", "JPPJ", n, primes, exponents, 15L);
            int length = Math.toIntExact(count.get(ValueLayout.JAVA_LONG, 0));
            List<PrimeFactor> factors = new ArrayList<>();
            for (int i = 0; i < length; i++) {
                factors.add(new PrimeFactor(new BigInteger(Long.toUnsignedString(
                        primes.get(ValueLayout.JAVA_LONG, 8L * i))),
                        exponents.get(ValueLayout.JAVA_INT, 4L * i)));
            }
            return List.copyOf(factors);
        }
    }

    /**
     * Factors an unsigned 128-bit integer within the C step budget.
     * @param n the integer from one through 2^128 - 1
     * @param maxSteps the unsigned 64-bit step budget
     * @return the factors found and the unsplit remainder
     * @throws SequencesException when n is zero or outside the unsigned 128-bit range
     */
    public static Factorization factorU128(BigInteger n, long maxSteps) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment primes = Native.buffer128(a, 40);
            MemorySegment exponents = a.allocate(40L * 4, 4);
            MemorySegment count = a.allocate(8, 8);
            MemorySegment rest = a.allocate(16, 16);
            Native.call(a, "rm_sequences_factor_u128", "QJPPJPP", Native.u128Value(a, n),
                    maxSteps, primes, exponents, 40L, count, rest);
            int length = Math.toIntExact(count.get(ValueLayout.JAVA_LONG, 0));
            List<PrimeFactor> factors = new ArrayList<>();
            for (int i = 0; i < length; i++) {
                factors.add(new PrimeFactor(Native.getU128(primes, 16L * i),
                        exponents.get(ValueLayout.JAVA_INT, 4L * i)));
            }
            return new Factorization(factors, Native.getU128(rest, 0));
        }
    }

    /**
     * Returns the product of the distinct prime divisors of n.
     * @param n the unsigned integer, at least one
     * @return the radical, unsigned
     * @throws SequencesException when n is zero
     */
    public static long radical(long n) {
        return u64("rm_sequences_radical", "J", n);
    }

    /**
     * Returns the C library's double precision quality of an abc triple.
     * @param a the first positive unsigned addend
     * @param b the second positive unsigned addend, coprime to a
     * @param c the unsigned sum of a and b
     * @return ln(c) divided by ln(radical(a b c))
     * @throws SequencesException when the triple is invalid or an intermediate overflows
     */
    public static double abcQuality(long a, long b, long c) {
        try (Arena arena = Arena.ofConfined()) {
            return run(arena, "rm_sequences_abc_quality", "JJJ", a, b, c)
                    .get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Returns the Euler totient of n. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long totient(long n) {
        return u64("rm_sequences_totient", "J", n);
    }

    /**
     * Returns the number of positive divisors of n. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long divisorCount(long n) {
        return u64("rm_sequences_divisor_count", "J", n);
    }

    /**
     * Returns the sum of the k-th powers of the positive divisors of n. Arguments and result are unsigned.
     *
     * @param k the unsigned argument k
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long divisorSigma(int k, long n) {
        return u64("rm_sequences_divisor_sigma", "IJ", k, n);
    }

    /**
     * Returns the binomial coefficient n over k. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @param k the unsigned argument k
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long binomial(long n, long k) {
        return u64("rm_sequences_binomial", "JJ", n, k);
    }

    /**
     * Returns the Catalan number. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long catalan(int n) {
        return u64("rm_sequences_catalan", "I", n);
    }

    /**
     * Returns the Bell number. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long bell(int n) {
        return u64("rm_sequences_bell", "I", n);
    }

    /**
     * Returns the Stirling number of the second kind. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @param k the unsigned argument k
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long stirling2(int n, int k) {
        return u64("rm_sequences_stirling2", "II", n, k);
    }

    /**
     * Returns the unsigned Stirling number of the first kind. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @param k the unsigned argument k
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long stirling1(int n, int k) {
        return u64("rm_sequences_stirling1", "II", n, k);
    }

    /**
     * Returns the factorial. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long factorial(int n) {
        return u64("rm_sequences_factorial", "I", n);
    }

    /**
     * Returns the double factorial. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long doubleFactorial(int n) {
        return u64("rm_sequences_double_factorial", "I", n);
    }

    /**
     * Returns the subfactorial. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long subfactorial(int n) {
        return u64("rm_sequences_subfactorial", "I", n);
    }

    /**
     * Returns the n-th s-gonal number. Arguments and result are unsigned.
     *
     * @param s the unsigned argument s
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long polygonal(int s, long n) {
        return u64("rm_sequences_polygonal", "IJ", s, n);
    }

    /**
     * Returns the n-th s-gonal pyramidal number. Arguments and result are unsigned.
     *
     * @param s the unsigned argument s
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long pyramidal(int s, long n) {
        return u64("rm_sequences_pyramidal", "IJ", s, n);
    }

    /**
     * Returns the Fibonacci number. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long fibonacci(int n) {
        return u64("rm_sequences_fibonacci", "I", n);
    }

    /**
     * Returns the Lucas number. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long lucas(int n) {
        return u64("rm_sequences_lucas", "I", n);
    }

    /**
     * Returns the smallest prime above n. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long nextPrime(long n) {
        return u64("rm_sequences_next_prime", "J", n);
    }

    /**
     * Returns the largest prime below n. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long prevPrime(long n) {
        return u64("rm_sequences_prev_prime", "J", n);
    }

    /**
     * Returns the prime at the one-based index n. Arguments and result are unsigned.
     *
     * @param n the unsigned argument n
     * @return the exact result, unsigned
     * @throws SequencesException when the input is rejected or the result does not fit 64 bits
     */
    public static long nthPrime(int n) {
        return u64("rm_sequences_nth_prime", "I", n);
    }

    /**
     * Returns the number of distinct prime factors of n.
     *
     * @param n the unsigned argument, 1 or more
     * @return the count
     * @throws SequencesException when n is 0
     */
    public static int omega(long n) {
        return u32("rm_sequences_omega", "J", n);
    }

    /**
     * Returns the number of prime factors with multiplicity of n.
     *
     * @param n the unsigned argument, 1 or more
     * @return the count
     * @throws SequencesException when n is 0
     */
    public static int bigOmega(long n) {
        return u32("rm_sequences_big_omega", "J", n);
    }

    /**
     * Returns the Moebius sign of n.
     *
     * @param n the unsigned argument, 1 or more
     * @return -1, 0 or 1
     * @throws SequencesException when n is 0
     */
    public static int mobius(long n) {
        try (Arena a = Arena.ofConfined()) {
            return run(a, "rm_sequences_mobius", "J", n).get(ValueLayout.JAVA_BYTE, 0);
        }
    }

    /**
     * Returns the Motzkin number, checked in 64 bits. The argument and the result are unsigned.
     *
     * @param n the unsigned index, from 0
     * @return the exact result, unsigned
     * @throws SequencesException when the result does not fit 64 bits
     */
    public static long motzkin(int n) {
        return u64("rm_sequences_motzkin", "I", n);
    }

    /**
     * Returns the Motzkin number, checked in 128 bits. The argument is unsigned.
     *
     * @param n the unsigned index, from 0
     * @return the exact result
     * @throws SequencesException when the result does not fit 128 bits
     */
    public static BigInteger motzkinU128(int n) {
        try (Arena a = Arena.ofConfined()) {
            return Native.getU128(run(a, "rm_sequences_motzkin_u128", "I", n), 0);
        }
    }

    /**
     * Returns the large Schroeder number, checked in 64 bits. The argument and the result are unsigned.
     *
     * @param n the unsigned index, from 0
     * @return the exact result, unsigned
     * @throws SequencesException when the result does not fit 64 bits
     */
    public static long schroederLarge(int n) {
        return u64("rm_sequences_schroeder_large", "I", n);
    }

    /**
     * Returns the large Schroeder number, checked in 128 bits. The argument is unsigned.
     *
     * @param n the unsigned index, from 0
     * @return the exact result
     * @throws SequencesException when the result does not fit 128 bits
     */
    public static BigInteger schroederLargeU128(int n) {
        try (Arena a = Arena.ofConfined()) {
            return Native.getU128(run(a, "rm_sequences_schroeder_large_u128", "I", n), 0);
        }
    }

    /**
     * Returns the small Schroeder number, checked in 64 bits. The argument and the result are unsigned.
     *
     * @param n the unsigned index, from 0
     * @return the exact result, unsigned
     * @throws SequencesException when the result does not fit 64 bits
     */
    public static long schroederSmall(int n) {
        return u64("rm_sequences_schroeder_small", "I", n);
    }

    /**
     * Returns the small Schroeder number, checked in 128 bits. The argument is unsigned.
     *
     * @param n the unsigned index, from 0
     * @return the exact result
     * @throws SequencesException when the result does not fit 128 bits
     */
    public static BigInteger schroederSmallU128(int n) {
        try (Arena a = Arena.ofConfined()) {
            return Native.getU128(run(a, "rm_sequences_schroeder_small_u128", "I", n), 0);
        }
    }

    private static final long NAMED_LAST = 200L;

    private static long workLen(int n) {
        return 2L * (Math.min(Integer.toUnsignedLong(n), NAMED_LAST) + 1L);
    }

    /**
     * Returns the number of 128-bit work entries that zigzag needs for index n.
     *
     * @param n the unsigned index, from 0
     * @return 2 (n + 1)
     */
    public static long zigzagWorkLen(int n) {
        return 2L * (Integer.toUnsignedLong(n) + 1L);
    }

    /**
     * Returns the zigzag (Euler up/down) number, checked in 64 bits. The result is unsigned.
     * The method allocates the work buffer itself. An index above 200 always overflows.
     *
     * @param n the unsigned index, from 0
     * @return the exact result, unsigned
     * @throws SequencesException when the result does not fit 64 bits
     */
    public static long zigzag(int n) {
        try (Arena a = Arena.ofConfined()) {
            long len = workLen(n);
            MemorySegment work = Native.buffer128(a, len);
            return run(a, "rm_sequences_zigzag", "IPJ", n, work, len).get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Returns the zigzag (Euler up/down) number, checked in 128 bits.
     * The method allocates the work buffer itself. An index above 200 always overflows.
     *
     * @param n the unsigned index, from 0
     * @return the exact result
     * @throws SequencesException when the result does not fit 128 bits
     */
    public static BigInteger zigzagU128(int n) {
        try (Arena a = Arena.ofConfined()) {
            long len = workLen(n);
            MemorySegment work = Native.buffer128(a, len);
            return Native.getU128(run(a, "rm_sequences_zigzag_u128", "IPJ", n, work, len), 0);
        }
    }

    /**
     * Returns the Bernoulli number as a fraction in lowest terms. B(1) is -1/2.
     *
     * @param n the unsigned index, from 0
     * @return the numerator and the denominator
     * @throws SequencesException when the result does not fit 128 bits
     */
    public static Fraction bernoulli(int n) {
        try (Arena a = Arena.ofConfined()) {
            long len = workLen(n);
            MemorySegment work = Native.buffer128(a, len);
            MemorySegment num = a.allocate(16, 16);
            MemorySegment den = a.allocate(16, 16);
            Native.call(a, "rm_sequences_bernoulli", "IPJPP", n, work, len, num, den);
            return new Fraction(Native.get128(num, 0), Native.getU128(den, 0));
        }
    }

    /**
     * Returns the Genocchi number, checked in 128 bits (signed).
     *
     * @param n the unsigned index, from 0
     * @return the exact result
     * @throws SequencesException when the result does not fit 128 bits
     */
    public static BigInteger genocchi(int n) {
        try (Arena a = Arena.ofConfined()) {
            long len = workLen(n);
            MemorySegment work = Native.buffer128(a, len);
            return Native.get128(run(a, "rm_sequences_genocchi", "IPJ", n, work, len), 0);
        }
    }

    /**
     * Tells if n is prime.
     *
     * @param n the unsigned argument
     * @return true when n is prime
     */
    public static boolean isPrime(long n) {
        return u32("rm_sequences_is_prime", "J", n) != 0;
    }

    /**
     * Returns the index of x among the s-gonal numbers.
     *
     * @param s the unsigned number of sides, 3 or more
     * @param x the unsigned number to look up
     * @return the index, or empty when x is not s-gonal
     * @throws SequencesException when s is below 3
     */
    public static OptionalLong polygonalIndex(int s, long x) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(16, 16);
            MemorySegment found = a.allocate(16, 16);
            Native.call(a, "rm_sequences_polygonal_index", "IJPP", s, x, out, found);
            return found.get(ValueLayout.JAVA_INT, 0) != 0
                    ? OptionalLong.of(out.get(ValueLayout.JAVA_LONG, 0)) : OptionalLong.empty();
        }
    }

    /**
     * Returns the index of x among the Fibonacci numbers.
     *
     * @param x the number to look up, from 0 up to 2^128 - 1
     * @return the unsigned index, or empty when x is not a Fibonacci number
     */
    public static OptionalInt fibonacciIndex(BigInteger x) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = a.allocate(16, 16);
            MemorySegment found = a.allocate(16, 16);
            Native.call(a, "rm_sequences_fibonacci_index", "QPP", Native.u128Value(a, x), out,
                    found);
            return found.get(ValueLayout.JAVA_INT, 0) != 0
                    ? OptionalInt.of(out.get(ValueLayout.JAVA_INT, 0)) : OptionalInt.empty();
        }
    }

    /**
     * Fills {@code out} with the first Fibonacci numbers. The values are unsigned.
     *
     * @param out the array to fill; its length is the count
     * @throws SequencesException when a value does not fit 64 bits
     */
    public static void fibonacciInto(long[] out) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment seg = Native.buffer64(a, out.length);
            Native.call(a, "rm_sequences_fibonacci_into", "PJ", seg, (long) out.length);
            MemorySegment.copy(seg, ValueLayout.JAVA_LONG, 0, out, 0, out.length);
        }
    }

    /**
     * Fills {@code out} with a prefix of the partition numbers. The values are unsigned.
     *
     * @param out the array to fill; its length is the count
     * @throws SequencesException when a value does not fit 64 bits
     */
    public static void partitionsInto(long[] out) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment seg = Native.buffer64(a, out.length);
            Native.call(a, "rm_sequences_partitions_into", "PJ", seg, (long) out.length);
            MemorySegment.copy(seg, ValueLayout.JAVA_LONG, 0, out, 0, out.length);
        }
    }

    /**
     * Fills {@code out} with a prefix of the distinct partition numbers. The values are unsigned.
     *
     * @param out the array to fill; its length is the count
     * @throws SequencesException when a value does not fit 64 bits
     */
    public static void distinctPartitionsInto(long[] out) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment seg = Native.buffer64(a, out.length);
            Native.call(a, "rm_sequences_distinct_partitions_into", "PJ", seg, (long) out.length);
            MemorySegment.copy(seg, ValueLayout.JAVA_LONG, 0, out, 0, out.length);
        }
    }

    /**
     * Fills {@code out} with the first primes. The values are unsigned.
     *
     * @param out the array to fill; its length is the count
     * @throws SequencesException when a value does not fit 64 bits
     */
    public static void primesInto(long[] out) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment seg = Native.buffer64(a, out.length);
            Native.call(a, "rm_sequences_primes_into", "PJ", seg, (long) out.length);
            MemorySegment.copy(seg, ValueLayout.JAVA_LONG, 0, out, 0, out.length);
        }
    }

    /**
     * Returns the binomial transform of a.
     *
     * @param a the terms
     * @return the transformed terms, as many as a has
     * @throws SequencesException when a term is out of range or a result does not fit 128 bits
     */
    public static BigInteger[] binomialTransform(BigInteger[] a) {
        return binomialTransform(a, a.length);
    }

    /**
     * Returns the binomial transform of a with an output buffer of {@code outLen} places.
     *
     * @param a the terms
     * @param outLen the size of the output buffer; below a.length it is rejected
     * @return the transformed terms, as many as a has
     * @throws SequencesException when the input is rejected or a result does not fit 128 bits
     */
    public static BigInteger[] binomialTransform(BigInteger[] a, int outLen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = Native.array128(arena, a, "a");
            MemorySegment out = Native.buffer128(arena, outLen);
            Native.call(arena, "rm_sequences_binomial_transform", "PJPJ", in, (long) a.length, out,
                    (long) outLen);
            return read(out, a.length);
        }
    }

    /**
     * Returns the inverse binomial transform of a.
     *
     * @param a the terms
     * @return the transformed terms, as many as a has
     * @throws SequencesException when a term is out of range or a result does not fit 128 bits
     */
    public static BigInteger[] inverseBinomialTransform(BigInteger[] a) {
        return inverseBinomialTransform(a, a.length);
    }

    /**
     * Returns the inverse binomial transform of a with an output buffer of {@code outLen} places.
     *
     * @param a the terms
     * @param outLen the size of the output buffer; below a.length it is rejected
     * @return the transformed terms, as many as a has
     * @throws SequencesException when the input is rejected or a result does not fit 128 bits
     */
    public static BigInteger[] inverseBinomialTransform(BigInteger[] a, int outLen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = Native.array128(arena, a, "a");
            MemorySegment out = Native.buffer128(arena, outLen);
            Native.call(arena, "rm_sequences_inverse_binomial_transform", "PJPJ", in, (long) a.length, out,
                    (long) outLen);
            return read(out, a.length);
        }
    }

    /**
     * Returns the Moebius transform of a.
     *
     * @param a the terms
     * @return the transformed terms, as many as a has
     * @throws SequencesException when a term is out of range or a result does not fit 128 bits
     */
    public static BigInteger[] mobiusTransform(BigInteger[] a) {
        return mobiusTransform(a, a.length);
    }

    /**
     * Returns the Moebius transform of a with an output buffer of {@code outLen} places.
     *
     * @param a the terms
     * @param outLen the size of the output buffer; below a.length it is rejected
     * @return the transformed terms, as many as a has
     * @throws SequencesException when the input is rejected or a result does not fit 128 bits
     */
    public static BigInteger[] mobiusTransform(BigInteger[] a, int outLen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = Native.array128(arena, a, "a");
            MemorySegment out = Native.buffer128(arena, outLen);
            Native.call(arena, "rm_sequences_mobius_transform", "PJPJ", in, (long) a.length, out,
                    (long) outLen);
            return read(out, a.length);
        }
    }

    /**
     * Returns the inverse Moebius transform of a.
     *
     * @param a the terms
     * @return the transformed terms, as many as a has
     * @throws SequencesException when a term is out of range or a result does not fit 128 bits
     */
    public static BigInteger[] inverseMobiusTransform(BigInteger[] a) {
        return inverseMobiusTransform(a, a.length);
    }

    /**
     * Returns the inverse Moebius transform of a with an output buffer of {@code outLen} places.
     *
     * @param a the terms
     * @param outLen the size of the output buffer; below a.length it is rejected
     * @return the transformed terms, as many as a has
     * @throws SequencesException when the input is rejected or a result does not fit 128 bits
     */
    public static BigInteger[] inverseMobiusTransform(BigInteger[] a, int outLen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = Native.array128(arena, a, "a");
            MemorySegment out = Native.buffer128(arena, outLen);
            Native.call(arena, "rm_sequences_inverse_mobius_transform", "PJPJ", in, (long) a.length, out,
                    (long) outLen);
            return read(out, a.length);
        }
    }

    /**
     * Returns the Euler transform of a.
     *
     * @param a the terms
     * @return the transformed terms, as many as a has
     * @throws SequencesException when a result does not fit 128 bits
     */
    public static BigInteger[] eulerTransform(BigInteger[] a) {
        return eulerTransform(a, a.length, a.length);
    }

    /**
     * Returns the Euler transform of a with buffers of the given sizes.
     *
     * @param a the terms
     * @param outLen the size of the output buffer; it must be at least a.length
     * @param workLen the size of the scratch buffer; it must be at least a.length
     * @return the transformed terms, as many as a has
     * @throws SequencesException when a buffer is too short or a result does not fit 128 bits
     */
    public static BigInteger[] eulerTransform(BigInteger[] a, int outLen, int workLen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = Native.array128(arena, a, "a");
            MemorySegment out = Native.buffer128(arena, outLen);
            MemorySegment work = Native.buffer128(arena, workLen);
            Native.call(arena, "rm_sequences_euler_transform", "PJPJPJ", in, (long) a.length, out,
                    (long) outLen, work, (long) workLen);
            return read(out, a.length);
        }
    }

    /**
     * Returns the inverse Euler transform of a.
     *
     * @param a the terms
     * @return the transformed terms, as many as a has
     * @throws SequencesException when a result does not fit 128 bits
     */
    public static BigInteger[] inverseEulerTransform(BigInteger[] a) {
        return inverseEulerTransform(a, a.length, a.length);
    }

    /**
     * Returns the inverse Euler transform of a with buffers of the given sizes.
     *
     * @param a the terms
     * @param outLen the size of the output buffer; it must be at least a.length
     * @param workLen the size of the scratch buffer; it must be at least a.length
     * @return the transformed terms, as many as a has
     * @throws SequencesException when a buffer is too short or a result does not fit 128 bits
     */
    public static BigInteger[] inverseEulerTransform(BigInteger[] a, int outLen, int workLen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = Native.array128(arena, a, "a");
            MemorySegment out = Native.buffer128(arena, outLen);
            MemorySegment work = Native.buffer128(arena, workLen);
            Native.call(arena, "rm_sequences_inverse_euler_transform", "PJPJPJ", in, (long) a.length, out,
                    (long) outLen, work, (long) workLen);
            return read(out, a.length);
        }
    }

    private static BigInteger[] read(MemorySegment seg, int count) {
        BigInteger[] r = new BigInteger[count];
        for (int i = 0; i < count; i++) {
            r[i] = Native.get128(seg, 16L * i);
        }
        return r;
    }

    /**
     * Finds the shortest recurrence of seq over the field of remainders modulo p.
     *
     * @param seq the unsigned terms, each below p
     * @param p an unsigned prime
     * @return the coefficients of the recurrence (unsigned); empty when the recurrence has length 0
     * @throws SequencesException when p is not prime or a term is p or more
     */
    public static long[] berlekampMassey(long[] seq, long p) {
        return berlekampMassey(seq, p, seq.length, 2 * seq.length + 2);
    }

    /**
     * Finds the shortest recurrence of seq modulo p with buffers of the given sizes.
     *
     * @param seq the unsigned terms, each below p
     * @param p an unsigned prime
     * @param outLen the size of the output buffer; at least seq.length
     * @param workLen the size of the scratch buffer; at least 2 * seq.length + 2
     * @return the coefficients of the recurrence (unsigned)
     * @throws SequencesException when the input is rejected
     */
    public static long[] berlekampMassey(long[] seq, long p, int outLen, int workLen) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment in = Native.array64(a, seq);
            MemorySegment out = Native.buffer64(a, outLen);
            MemorySegment work = Native.buffer64(a, workLen);
            MemorySegment written = a.allocate(16, 16);
            Native.call(a, "rm_sequences_berlekamp_massey", "PJJPJPJP", in, (long) seq.length,
                    p, out, (long) outLen, work, (long) workLen, written);
            long[] r = new long[(int) written.get(ValueLayout.JAVA_LONG, 0)];
            MemorySegment.copy(out, ValueLayout.JAVA_LONG, 0, r, 0, r.length);
            return r;
        }
    }

    /**
     * Guesses the shortest recurrence with whole-number coefficients that makes seq.
     *
     * @param seq the terms
     * @return the coefficients, or empty when no recurrence of length at most half of seq exists
     * @throws SequencesException when a step does not fit 128 bits
     */
    public static Optional<BigInteger[]> guessLinearRecurrence(BigInteger[] seq) {
        return guessLinearRecurrence(seq, seq.length, 5 * seq.length + 2);
    }

    /**
     * Guesses a recurrence with buffers of the given sizes.
     *
     * @param seq the terms
     * @param outLen the size of the output buffer; at least seq.length
     * @param workLen the size of the scratch buffer; at least 5 * seq.length + 2
     * @return the coefficients, or empty when no recurrence exists
     * @throws SequencesException when the input is rejected or a step does not fit 128 bits
     */
    public static Optional<BigInteger[]> guessLinearRecurrence(BigInteger[] seq, int outLen,
            int workLen) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment in = Native.array128(a, seq, "seq");
            MemorySegment out = Native.buffer128(a, outLen);
            MemorySegment work = Native.buffer64(a, workLen);
            MemorySegment written = a.allocate(16, 16);
            MemorySegment found = a.allocate(16, 16);
            Native.call(a, "rm_sequences_guess_linear_recurrence", "PJPJPJPP", in,
                    (long) seq.length, out, (long) outLen, work, (long) workLen, written, found);
            if (found.get(ValueLayout.JAVA_INT, 0) == 0) {
                return Optional.empty();
            }
            return Optional.of(read(out, (int) written.get(ValueLayout.JAVA_LONG, 0)));
        }
    }

    /**
     * Returns the n-th term of a linear recurrence.
     *
     * @param coeffs the coefficients, previous term first; at least one
     * @param init the first terms, as many as coeffs
     * @param n the unsigned index, from 0
     * @return the exact term
     * @throws SequencesException when the input is rejected or a step does not fit 128 bits
     */
    public static BigInteger linearRecurrenceNth(BigInteger[] coeffs, BigInteger[] init, long n) {
        return linearRecurrenceNth(coeffs, init, n, coeffs.length);
    }

    /**
     * Returns the n-th term of a linear recurrence with a scratch buffer of the given size.
     *
     * @param coeffs the coefficients, previous term first; at least one
     * @param init the first terms, as many as coeffs
     * @param n the unsigned index, from 0
     * @param workLen the size of the scratch buffer; at least coeffs.length
     * @return the exact term
     * @throws SequencesException when the input is rejected or a step does not fit 128 bits
     */
    public static BigInteger linearRecurrenceNth(BigInteger[] coeffs, BigInteger[] init, long n,
            int workLen) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment c = Native.array128(a, coeffs, "coeffs");
            MemorySegment i = Native.array128(a, init, "init");
            MemorySegment work = Native.buffer128(a, workLen);
            MemorySegment out = a.allocate(16, 16);
            Native.call(a, "rm_sequences_linear_recurrence_nth", "PJPJJPJP", c,
                    (long) coeffs.length, i, (long) init.length, n, work, (long) workLen, out);
            return Native.get128(out, 0);
        }
    }

    /**
     * Returns the n-th term of a linear recurrence modulo p.
     *
     * @param coeffs the unsigned coefficients, each below p; at least one
     * @param init the unsigned first terms, each below p, as many as coeffs
     * @param n the unsigned index, from 0
     * @param p the unsigned modulus, 2 or more
     * @return the unsigned term modulo p
     * @throws SequencesException when the input is rejected
     */
    public static long linearRecurrenceNthMod(long[] coeffs, long[] init, long n, long p) {
        return linearRecurrenceNthMod(coeffs, init, n, p, 4 * coeffs.length);
    }

    /**
     * Returns the n-th term modulo p with a scratch buffer of the given size.
     *
     * @param coeffs the unsigned coefficients, each below p; at least one
     * @param init the unsigned first terms, each below p, as many as coeffs
     * @param n the unsigned index, from 0
     * @param p the unsigned modulus, 2 or more
     * @param workLen the size of the scratch buffer; at least 4 * coeffs.length
     * @return the unsigned term modulo p
     * @throws SequencesException when the input is rejected
     */
    public static long linearRecurrenceNthMod(long[] coeffs, long[] init, long n, long p,
            int workLen) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment c = Native.array64(a, coeffs);
            MemorySegment i = Native.array64(a, init);
            MemorySegment work = Native.buffer64(a, workLen);
            MemorySegment out = a.allocate(16, 16);
            Native.call(a, "rm_sequences_linear_recurrence_nth_mod", "PJPJJJPJP", c,
                    (long) coeffs.length, i, (long) init.length, n, p, work, (long) workLen, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }
}
