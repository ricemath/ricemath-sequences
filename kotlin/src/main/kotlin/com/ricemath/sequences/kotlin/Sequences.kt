package com.ricemath.sequences.kotlin

import com.ricemath.sequences.Sequences as J
import java.math.BigInteger

/** An exact fraction in lowest terms, with the fields `numerator` and `denominator`. */
typealias Fraction = com.ricemath.sequences.Fraction

/** The kind of an error. */
typealias ErrorKind = com.ricemath.sequences.ErrorKind

/** The error that every call raises. It has `kind`, `position`, `field` and `reason`. */
typealias SequencesException = com.ricemath.sequences.SequencesException

/**
 * Exact integer sequences. Each function calls the Java package, which calls the C library. A
 * `Long` stands for an unsigned 64-bit number and an `Int` for an unsigned 32-bit number, where the
 * page says unsigned. Every result is exact. A result that does not fit gives an overflow error.
 */
object Sequences {
    /** Returns the version text of the core library. */
    fun version(): String = J.version()

    /** Returns the Euler totient of n. Throws [SequencesException] when the call fails. */
    fun totient(n: Long): Long = J.totient(n)

    /** Returns the number of divisors of n. Throws [SequencesException] when the call fails. */
    fun divisorCount(n: Long): Long = J.divisorCount(n)

    /** Returns the sum of the k-th powers of the divisors of n. Throws [SequencesException] when the call fails. */
    fun divisorSigma(k: Int, n: Long): Long = J.divisorSigma(k, n)

    /** Returns the number of ways to pick k of n. Throws [SequencesException] when the call fails. */
    fun binomial(n: Long, k: Long): Long = J.binomial(n, k)

    /** Returns the n-th Catalan number. Throws [SequencesException] when the call fails. */
    fun catalan(n: Int): Long = J.catalan(n)

    /** Returns the n-th Bell number. Throws [SequencesException] when the call fails. */
    fun bell(n: Int): Long = J.bell(n)

    /** Returns the Stirling number of the second kind. Throws [SequencesException] when the call fails. */
    fun stirling2(n: Int, k: Int): Long = J.stirling2(n, k)

    /** Returns the unsigned Stirling number of the first kind. Throws [SequencesException] when the call fails. */
    fun stirling1(n: Int, k: Int): Long = J.stirling1(n, k)

    /** Returns the n!. Throws [SequencesException] when the call fails. */
    fun factorial(n: Int): Long = J.factorial(n)

    /** Returns the n!!. Throws [SequencesException] when the call fails. */
    fun doubleFactorial(n: Int): Long = J.doubleFactorial(n)

    /** Returns the number of derangements of n things. Throws [SequencesException] when the call fails. */
    fun subfactorial(n: Int): Long = J.subfactorial(n)

    /** Returns the n-th polygonal number with the given number of sides. Throws [SequencesException] when the call fails. */
    fun polygonal(sides: Int, n: Long): Long = J.polygonal(sides, n)

    /** Returns the n-th pyramidal number with the given number of sides. Throws [SequencesException] when the call fails. */
    fun pyramidal(sides: Int, n: Long): Long = J.pyramidal(sides, n)

    /** Returns the n-th Fibonacci number. Throws [SequencesException] when the call fails. */
    fun fibonacci(n: Int): Long = J.fibonacci(n)

    /** Returns the n-th Lucas number. Throws [SequencesException] when the call fails. */
    fun lucas(n: Int): Long = J.lucas(n)

    /** Returns the smallest prime above n. Throws [SequencesException] when the call fails. */
    fun nextPrime(n: Long): Long = J.nextPrime(n)

    /** Returns the largest prime below n. Throws [SequencesException] when the call fails. */
    fun prevPrime(n: Long): Long = J.prevPrime(n)

    /** Returns the n-th prime. Throws [SequencesException] when the call fails. */
    fun nthPrime(n: Int): Long = J.nthPrime(n)

    /** Returns the number of distinct prime factors of n. Throws [SequencesException] when the call fails. */
    fun omega(n: Long): Int = J.omega(n)

    /** Returns the number of prime factors of n with multiplicity. Throws [SequencesException] when the call fails. */
    fun bigOmega(n: Long): Int = J.bigOmega(n)

    /** Returns the Moebius function of n. Throws [SequencesException] when the call fails. */
    fun mobius(n: Long): Int = J.mobius(n)

    /** Returns the n-th Motzkin number, 64 bits. Throws [SequencesException] when the call fails. */
    fun motzkin(n: Int): Long = J.motzkin(n)

    /** Returns the n-th Motzkin number, 128 bits. Throws [SequencesException] when the call fails. */
    fun motzkinU128(n: Int): BigInteger = J.motzkinU128(n)

    /** Returns the n-th large Schroeder number, 64 bits. Throws [SequencesException] when the call fails. */
    fun schroederLarge(n: Int): Long = J.schroederLarge(n)

    /** Returns the n-th large Schroeder number, 128 bits. Throws [SequencesException] when the call fails. */
    fun schroederLargeU128(n: Int): BigInteger = J.schroederLargeU128(n)

    /** Returns the n-th small Schroeder number, 64 bits. Throws [SequencesException] when the call fails. */
    fun schroederSmall(n: Int): Long = J.schroederSmall(n)

    /** Returns the n-th small Schroeder number, 128 bits. Throws [SequencesException] when the call fails. */
    fun schroederSmallU128(n: Int): BigInteger = J.schroederSmallU128(n)

    /** Returns the work buffer size that zigzag needs for n. Throws [SequencesException] when the call fails. */
    fun zigzagWorkLen(n: Int): Long = J.zigzagWorkLen(n)

    /** Returns the n-th zigzag (Euler up/down) number, 64 bits. Throws [SequencesException] when the call fails. */
    fun zigzag(n: Int): Long = J.zigzag(n)

    /** Returns the n-th zigzag (Euler up/down) number, 128 bits. Throws [SequencesException] when the call fails. */
    fun zigzagU128(n: Int): BigInteger = J.zigzagU128(n)

    /** Returns the n-th Bernoulli number as an exact fraction. Throws [SequencesException] when the call fails. */
    fun bernoulli(n: Int): Fraction = J.bernoulli(n)

    /** Returns the n-th Genocchi number. Throws [SequencesException] when the call fails. */
    fun genocchi(n: Int): BigInteger = J.genocchi(n)

    /** Returns the whether n is prime. Throws [SequencesException] when the call fails. */
    fun isPrime(n: Long): Boolean = J.isPrime(n)

    /** Returns the index of [x] in the polygonal numbers of [sides] sides, or null when none. */
    fun polygonalIndex(sides: Int, x: Long): Long? {
        val r = J.polygonalIndex(sides, x)
        return if (r.isPresent) r.asLong else null
    }

    /** Returns the index n when [x] is the Fibonacci number F(n), or null when it is not one. */
    fun fibonacciIndex(x: BigInteger): Int? {
        val r = J.fibonacciIndex(x)
        return if (r.isPresent) r.asInt else null
    }

    /** Fills [out] with the first Fibonacci numbers. */
    fun fibonacciInto(out: LongArray) { J.fibonacciInto(out) }

    /** Fills [out] with the first partition numbers. */
    fun partitionsInto(out: LongArray) { J.partitionsInto(out) }

    /** Fills [out] with the first distinct partition numbers. */
    fun distinctPartitionsInto(out: LongArray) { J.distinctPartitionsInto(out) }

    /** Fills [out] with the first primes. */
    fun primesInto(out: LongArray) { J.primesInto(out) }

    /** Applies the binomialTransform to [a]. [outLen] is the output length; the default is the length that the function needs. */
    fun binomialTransform(a: Array<BigInteger>, outLen: Int? = null): Array<BigInteger> =
        if (outLen == null) J.binomialTransform(a) else J.binomialTransform(a, outLen)

    /** Applies the inverseBinomialTransform to [a]. [outLen] is the output length; the default is the length that the function needs. */
    fun inverseBinomialTransform(a: Array<BigInteger>, outLen: Int? = null): Array<BigInteger> =
        if (outLen == null) J.inverseBinomialTransform(a) else J.inverseBinomialTransform(a, outLen)

    /** Applies the mobiusTransform to [a]. [outLen] is the output length; the default is the length that the function needs. */
    fun mobiusTransform(a: Array<BigInteger>, outLen: Int? = null): Array<BigInteger> =
        if (outLen == null) J.mobiusTransform(a) else J.mobiusTransform(a, outLen)

    /** Applies the inverseMobiusTransform to [a]. [outLen] is the output length; the default is the length that the function needs. */
    fun inverseMobiusTransform(a: Array<BigInteger>, outLen: Int? = null): Array<BigInteger> =
        if (outLen == null) J.inverseMobiusTransform(a) else J.inverseMobiusTransform(a, outLen)

    /** Applies the eulerTransform to [a]. [outLen] and [workLen] are buffer sizes; give both or none. */
    fun eulerTransform(a: Array<BigInteger>, outLen: Int? = null, workLen: Int? = null): Array<BigInteger> {
        require((outLen == null) == (workLen == null)) { "give both outLen and workLen, or none" }
        return if (outLen == null || workLen == null) J.eulerTransform(a) else J.eulerTransform(a, outLen, workLen)
    }

    /** Applies the inverseEulerTransform to [a]. [outLen] and [workLen] are buffer sizes; give both or none. */
    fun inverseEulerTransform(a: Array<BigInteger>, outLen: Int? = null, workLen: Int? = null): Array<BigInteger> {
        require((outLen == null) == (workLen == null)) { "give both outLen and workLen, or none" }
        return if (outLen == null || workLen == null) J.inverseEulerTransform(a) else J.inverseEulerTransform(a, outLen, workLen)
    }

    /** Returns the shortest recurrence of [seq] modulo the prime [p]. Buffer sizes: give both or none. */
    fun berlekampMassey(seq: LongArray, p: Long, outLen: Int? = null, workLen: Int? = null): LongArray {
        require((outLen == null) == (workLen == null)) { "give both outLen and workLen, or none" }
        return if (outLen == null || workLen == null) J.berlekampMassey(seq, p)
        else J.berlekampMassey(seq, p, outLen, workLen)
    }

    /** Returns the coefficients of a linear recurrence that fits [seq], or null when none fits. */
    fun guessLinearRecurrence(seq: Array<BigInteger>, outLen: Int? = null, workLen: Int? = null): Array<BigInteger>? {
        require((outLen == null) == (workLen == null)) { "give both outLen and workLen, or none" }
        val r = if (outLen == null || workLen == null) J.guessLinearRecurrence(seq)
        else J.guessLinearRecurrence(seq, outLen, workLen)
        return if (r.isPresent) r.get() else null
    }

    /** Returns term [n] of the recurrence with [coeffs] and start values [init]. */
    fun linearRecurrenceNth(coeffs: Array<BigInteger>, init: Array<BigInteger>, n: Long, workLen: Int? = null): BigInteger =
        if (workLen == null) J.linearRecurrenceNth(coeffs, init, n)
        else J.linearRecurrenceNth(coeffs, init, n, workLen)

    /** Returns term [n] of the recurrence modulo [p]. */
    fun linearRecurrenceNthMod(coeffs: LongArray, init: LongArray, n: Long, p: Long, workLen: Int? = null): Long =
        if (workLen == null) J.linearRecurrenceNthMod(coeffs, init, n, p)
        else J.linearRecurrenceNthMod(coeffs, init, n, p, workLen)
}
