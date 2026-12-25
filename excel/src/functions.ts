import { SequencesError, STATUS } from "../../wasm/js/sequences.js";
import { call as excelCall, engine, integer, result } from "./engine.ts";

// Core statuses include an argument position above the low-byte error kind.
function call<T>(fn: () => T): T {
  return excelCall(() => {
    try {
      return fn();
    } catch (error: unknown) {
      if (error instanceof SequencesError) error.status &= 255;
      throw error;
    }
  });
}
// The greatest double below 2^64; 2^64 - 1 rounds out of the u64 domain.
const MAX_N = 2 ** 64 - 2048;

/**
 * Count the integers from 1 through n that are coprime to n.
 * @customfunction TOTIENT
 * @param n Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048).
 * @returns Integer count of coprime integers; digit text above 2^53.
 */
export function totient(n: number): number | string {
  return call(() => result(engine().f64.totient(BigInt(integer(n, "n", MAX_N, 1)))));
}

/**
 * Return zero for a square factor, otherwise the parity sign of prime factors.
 * @customfunction MOBIUS
 * @param n Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048).
 * @returns Dimensionless integer sign: -1, 0, or 1.
 */
export function mobius(n: number): number {
  return call(() => engine().f64.mobius(BigInt(integer(n, "n", MAX_N, 1))));
}

/**
 * Count the positive divisors of n.
 * @customfunction DIVISOR_COUNT
 * @param n Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048).
 * @returns Integer count of positive divisors; digit text above 2^53.
 */
export function divisor_count(n: number): number | string {
  return call(() => result(engine().f64.divisorCount(BigInt(integer(n, "n", MAX_N, 1)))));
}

/**
 * Sum the k-th powers of the positive divisors of n.
 * @customfunction DIVISOR_SIGMA
 * @param k Dimensionless integer exponent, 0 through u32::MAX (4294967295).
 * @param n Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048).
 * @returns Integer sum of divisor powers; digit text above 2^53.
 */
export function divisor_sigma(k: number, n: number): number | string {
  return call(() =>
    result(
      engine().f64.divisorSigma(integer(k, "k", 2 ** 32 - 1), BigInt(integer(n, "n", MAX_N, 1))),
    ),
  );
}

const MAX_U32 = 2 ** 32 - 1;
const MAX_I128 = 2 ** 127 - 2 ** 74;
type Cell = number | string;
function length(value: number, name: string): number {
  return integer(value, name, 16777216);
}
function range(values: number[][], name: string, signed = false): bigint[] {
  return values
    .flat()
    .map((value) =>
      BigInt(integer(value, name, signed ? MAX_I128 : MAX_N, signed ? -(2 ** 127) : 0)),
    );
}
function signedResult(value: bigint): Cell {
  return value < -(2n ** 53n) ? value.toString() : result(value);
}
function column(values: readonly bigint[]): Cell[][] {
  return values.map((value) => [signedResult(value)]);
}
/** Count distinct prime factors.
 * @customfunction OMEGA
 * @param n Integer count, 1 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer count of distinct prime factors. */
export function omega(n: number): number {
  return call(() => engine().f64.omega(BigInt(integer(n, "n", MAX_N, 1))));
}
/** Count prime factors with multiplicity.
 * @customfunction BIG_OMEGA
 * @param n Integer count, 1 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer count of prime factors. */
export function big_omega(n: number): number {
  return call(() => engine().f64.bigOmega(BigInt(integer(n, "n", MAX_N, 1))));
}
/** Count k-element subsets of n elements.
 * @customfunction BINOMIAL
 * @param n Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @param k Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Exact integer count or term; digit text above 2^53. */
export function binomial(n: number, k: number): Cell {
  return call(() =>
    result(engine().f64.binomial(BigInt(integer(n, "n", MAX_N)), BigInt(integer(k, "k", MAX_N)))),
  );
}
/** Return the n-th Catalan number.
 * @customfunction CATALAN
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53. */
export function catalan(n: number): Cell {
  return call(() => result(engine().f64.catalan(integer(n, "n", MAX_U32))));
}
/** Count partitions of an n-element set.
 * @customfunction BELL
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53. */
export function bell(n: number): Cell {
  return call(() => result(engine().f64.bell(integer(n, "n", MAX_U32))));
}
/** Count partitions into k nonempty sets.
 * @customfunction STIRLING2
 * @param n Integer element count, 0 through 65535.
 * @param k Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53. */
export function stirling2(n: number, k: number): Cell {
  return call(() =>
    result(engine().f64.stirling2(integer(n, "n", MAX_U32), integer(k, "k", MAX_U32))),
  );
}
/** Count permutations with k cycles (unsigned).
 * @customfunction STIRLING1
 * @param n Integer element count, 0 through 65535.
 * @param k Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53. */
export function stirling1(n: number, k: number): Cell {
  return call(() =>
    result(engine().f64.stirling1(integer(n, "n", MAX_U32), integer(k, "k", MAX_U32))),
  );
}
/** Count permutations of n elements.
 * @customfunction FACTORIAL
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53. */
export function factorial(n: number): Cell {
  return call(() => result(engine().f64.factorial(integer(n, "n", MAX_U32))));
}
/** Multiply every second integer through n.
 * @customfunction DOUBLE_FACTORIAL
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53. */
export function double_factorial(n: number): Cell {
  return call(() => result(engine().f64.doubleFactorial(integer(n, "n", MAX_U32))));
}
/** Count permutations with no fixed points.
 * @customfunction SUBFACTORIAL
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53. */
export function subfactorial(n: number): Cell {
  return call(() => result(engine().f64.subfactorial(integer(n, "n", MAX_U32))));
}
/** Return the n-th s-gonal number.
 * @customfunction POLYGONAL
 * @param s Integer side count, 3 through u32::MAX (4294967295).
 * @param n Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Exact integer count or term; digit text above 2^53. */
export function polygonal(s: number, n: number): Cell {
  return call(() =>
    result(engine().f64.polygonal(integer(s, "s", MAX_U32, 3), BigInt(integer(n, "n", MAX_N)))),
  );
}
/** Sum s-gonal numbers through index n.
 * @customfunction PYRAMIDAL
 * @param s Integer side count, 3 through u32::MAX (4294967295).
 * @param n Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Exact integer count or term; digit text above 2^53. */
export function pyramidal(s: number, n: number): Cell {
  return call(() =>
    result(engine().f64.pyramidal(integer(s, "s", MAX_U32, 3), BigInt(integer(n, "n", MAX_N)))),
  );
}
/** Return the Fibonacci number with F(0) = 0 and F(1) = 1.
 * @customfunction FIBONACCI
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53. */
export function fibonacci(n: number): Cell {
  return call(() => result(engine().f64.fibonacci(integer(n, "n", MAX_U32))));
}
/** Find the index of an s-gonal number.
 * @customfunction POLYGONAL_INDEX
 * @param s Integer side count, 3 through u32::MAX (4294967295).
 * @param x Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer index; NUM error when no index exists; digit text above 2^53. */
export function polygonal_index(s: number, x: number): Cell {
  return call(() => {
    const index = engine().f64.polygonalIndex(
      integer(s, "s", MAX_U32, 3),
      BigInt(integer(x, "x", MAX_N)),
    );
    if (index === null) throw new SequencesError(STATUS.NO_VALUE, "no_value", "x");
    return result(index);
  });
}
/** Find the shortest linear recurrence over the prime field GF(p).
 * @customfunction BERLEKAMP_MASSEY
 * @param seq Integer residue range, row by row; each value from 0 through p - 1.
 * @param p Integer prime, 2 through u64::MAX; largest Excel input 2^64 - 2048.
 * @param out Integer buffer length, at least the number N of residues, at most 16777216.
 * @param work Integer scratch length, at least 2 N + 2, at most 16777216.
 * @returns Column of integer recurrence coefficients; digit text above 2^53. */
export function berlekamp_massey(seq: number[][], p: number, out: number, work: number): Cell[][] {
  return call(() =>
    column(
      engine().f64.berlekampMassey(
        range(seq, "seq"),
        BigInt(integer(p, "p", MAX_N, 2)),
        length(out, "out"),
        length(work, "work"),
      ),
    ),
  );
}
/** Apply the Euler transform to an integer sequence indexed from one.
 * @customfunction EULER_TRANSFORM
 * @param a Integer range in i128, row by row, indexed from one.
 * @param out Integer output length, at least the input length, at most 16777216.
 * @param work Integer scratch length, at least the input length, at most 16777216.
 * @returns Column of exact integer terms; digit text for magnitudes above 2^53. */
export function euler_transform(a: number[][], out: number, work: number): Cell[][] {
  return call(() =>
    column(
      engine().f64.eulerTransform(range(a, "a", true), length(out, "out"), length(work, "work")),
    ),
  );
}
/** Recover the integer sequence from its Euler transform, indexed from one.
 * @customfunction INVERSE_EULER_TRANSFORM
 * @param b Integer range in i128, row by row, indexed from one.
 * @param out Integer output length, at least the input length, at most 16777216.
 * @param work Integer scratch length, at least the input length, at most 16777216.
 * @returns Column of exact integer terms; digit text for magnitudes above 2^53. */
export function inverse_euler_transform(b: number[][], out: number, work: number): Cell[][] {
  return call(() =>
    column(
      engine().f64.inverseEulerTransform(
        range(b, "b", true),
        length(out, "out"),
        length(work, "work"),
      ),
    ),
  );
}
/** Return the Lucas number with L(0) = 2 and L(1) = 1.
 * @customfunction LUCAS
 * @param n Integer index, 0 through u32::MAX (4294967295).
 * @returns Integer term; digit text above 2^53. */
export function lucas(n: number): Cell {
  return call(() => result(engine().f64.lucas(integer(n, "n", MAX_U32))));
}
/** List Fibonacci numbers starting at F(0) = 0.
 * @customfunction FIBONACCI_INTO
 * @param out Integer term count, 0 through 16777216; u64 holds at most 94 terms.
 * @returns Column of integer terms; digit text above 2^53. */
export function fibonacci_into(out: number): Cell[][] {
  return call(() => column(engine().f64.fibonacciInto(length(out, "out"))));
}
/** Find the smallest Fibonacci index for a value.
 * @customfunction FIBONACCI_INDEX
 * @param x Integer value, 0 through u128::MAX; largest Excel input 2^128 - 2^75.
 * @returns Integer index; NUM error when no index exists. */
export function fibonacci_index(x: number): number {
  return call(() => {
    const index = engine().f64.fibonacciIndex(BigInt(integer(x, "x", 2 ** 128 - 2 ** 75)));
    if (index === null) throw new SequencesError(STATUS.NO_VALUE, "no_value", "x");
    return index;
  });
}
/** Infer an integer linear recurrence from a sequence prefix.
 * @customfunction GUESS_LINEAR_RECURRENCE
 * @param seq Integer range in i128, row by row.
 * @param out Integer coefficient buffer length, at least N terms, at most 16777216.
 * @param work Integer scratch length, at least 5 N + 2, at most 16777216.
 * @returns Column of integer coefficients; digit text above magnitude 2^53; NUM if absent. */
export function guess_linear_recurrence(seq: number[][], out: number, work: number): Cell[][] {
  return call(() => {
    const coefficients = engine().f64.guessLinearRecurrence(
      range(seq, "seq", true),
      length(out, "out"),
      length(work, "work"),
    );
    if (coefficients === null) throw new SequencesError(STATUS.NO_VALUE, "no_value", "seq");
    return column(coefficients);
  });
}
/** Evaluate a linear recurrence with checked i128 products and partial sums.
 * @customfunction LINEAR_RECURRENCE_NTH
 * @param coeffs Nonempty integer coefficient range in i128, row by row, length L.
 * @param init Integer initial term range in i128, row by row, exactly L terms.
 * @param n Integer index, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @param work Integer scratch length, at least L, at most 16777216.
 * @returns Integer term; digit text above magnitude 2^53. */
export function linear_recurrence_nth(
  coeffs: number[][],
  init: number[][],
  n: number,
  work: number,
): Cell {
  return call(() =>
    signedResult(
      engine().f64.linearRecurrenceNth(
        range(coeffs, "coeffs", true),
        range(init, "init", true),
        BigInt(integer(n, "n", MAX_N)),
        length(work, "work"),
      ),
    ),
  );
}
/** Evaluate a linear recurrence modulo p, which need not be prime.
 * @customfunction LINEAR_RECURRENCE_NTH_MOD
 * @param coeffs Nonempty integer residue range, row by row, 0 through p - 1, length L.
 * @param init Integer residue range, row by row, 0 through p - 1, exactly L terms.
 * @param n Integer index, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @param p Integer modulus, 2 through u64::MAX; largest Excel input 2^64 - 2048.
 * @param work Integer scratch length, at least 4 L, at most 16777216.
 * @returns Integer residue; digit text above 2^53. */
export function linear_recurrence_nth_mod(
  coeffs: number[][],
  init: number[][],
  n: number,
  p: number,
  work: number,
): Cell {
  return call(() =>
    result(
      engine().f64.linearRecurrenceNthMod(
        range(coeffs, "coeffs"),
        range(init, "init"),
        BigInt(integer(n, "n", MAX_N)),
        BigInt(integer(p, "p", MAX_N, 2)),
        length(work, "work"),
      ),
    ),
  );
}
/** List partition counts starting at p(0) = 1.
 * @customfunction PARTITIONS_INTO
 * @param out Integer term count, 0 through 16777216; u64 holds at most 417 terms.
 * @returns Column of integer counts; digit text above 2^53. */
export function partitions_into(out: number): Cell[][] {
  return call(() => column(engine().f64.partitionsInto(length(out, "out"))));
}
/** List counts of partitions into distinct parts starting at q(0) = 1.
 * @customfunction DISTINCT_PARTITIONS_INTO
 * @param out Integer term count, 0 through 16777216; u64 holds at most 792 terms.
 * @returns Column of integer counts; digit text above 2^53. */
export function distinct_partitions_into(out: number): Cell[][] {
  return call(() => column(engine().f64.distinctPartitionsInto(length(out, "out"))));
}
/** Test primality deterministically for a u64 integer.
 * @customfunction IS_PRIME
 * @param n Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns TRUE for a prime, FALSE otherwise. */
export function is_prime(n: number): boolean {
  return call(() => engine().f64.isPrime(BigInt(integer(n, "n", MAX_N))));
}
/** Find the smallest prime strictly above n.
 * @customfunction NEXT_PRIME
 * @param n Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer prime; digit text above 2^53; VALUE error on overflow. */
export function next_prime(n: number): Cell {
  return call(() => result(engine().f64.nextPrime(BigInt(integer(n, "n", MAX_N)))));
}
/** Find the largest prime strictly below n.
 * @customfunction PREV_PRIME
 * @param n Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer prime; digit text above 2^53; NUM error for n at most 2. */
export function prev_prime(n: number): Cell {
  return call(() => result(engine().f64.prevPrime(BigInt(integer(n, "n", MAX_N)))));
}
/** List primes starting at 2.
 * @customfunction PRIMES_INTO
 * @param out Integer prime count, 0 through 16777216.
 * @returns Column of integer primes; digit text above 2^53. */
export function primes_into(out: number): Cell[][] {
  return call(() => column(engine().f64.primesInto(length(out, "out"))));
}
/** Return the n-th prime, with prime 1 equal to 2.
 * @customfunction NTH_PRIME
 * @param n Integer index, 1 through u32::MAX (4294967295).
 * @returns Integer prime; digit text above 2^53. */
export function nth_prime(n: number): Cell {
  return call(() => result(engine().f64.nthPrime(integer(n, "n", MAX_U32, 1))));
}
/** The largest index that the named-number functions try; above it the result needs over 128 bits. */
const NAMED_MAX = 200;
function zigzagWork(n: number): number {
  return Number(engine().f64.zigzagWorkLen(Math.min(n, NAMED_MAX)));
}
/** Count Motzkin paths, the sum of C(n, 2k) Catalan(k): 1, 1, 2, 4, 9, 21.
 * @customfunction MOTZKIN
 * @param n Integer index, 0 through u32::MAX (4294967295); u64 holds up to n = 45.
 * @returns Integer count; digit text above 2^53; VALUE error on overflow. */
export function motzkin(n: number): Cell {
  return call(() => result(engine().f64.motzkin(integer(n, "n", MAX_U32))));
}
/** Count Motzkin paths, the sum of C(n, 2k) Catalan(k): 1, 1, 2, 4, 9, 21.
 * @customfunction MOTZKIN_U128
 * @param n Integer index, 0 through u32::MAX (4294967295); u128 holds up to n = 86.
 * @returns Integer count; digit text above 2^53; VALUE error on overflow. */
export function motzkin_u128(n: number): Cell {
  return call(() => result(engine().f64.motzkinU128(integer(n, "n", MAX_U32))));
}
/** Count large Schroeder paths: 1, 2, 6, 22, 90, 394.
 * @customfunction SCHROEDER_LARGE
 * @param n Integer index, 0 through u32::MAX (4294967295); u64 holds up to n = 28.
 * @returns Integer count; digit text above 2^53; VALUE error on overflow. */
export function schroeder_large(n: number): Cell {
  return call(() => result(engine().f64.schroederLarge(integer(n, "n", MAX_U32))));
}
/** Count large Schroeder paths: 1, 2, 6, 22, 90, 394.
 * @customfunction SCHROEDER_LARGE_U128
 * @param n Integer index, 0 through u32::MAX (4294967295); u128 holds up to n = 53.
 * @returns Integer count; digit text above 2^53; VALUE error on overflow. */
export function schroeder_large_u128(n: number): Cell {
  return call(() => result(engine().f64.schroederLargeU128(integer(n, "n", MAX_U32))));
}
/** Count small Schroeder paths: 1, 1, 3, 11, 45, 197.
 * @customfunction SCHROEDER_SMALL
 * @param n Integer index, 0 through u32::MAX (4294967295); u64 holds up to n = 28.
 * @returns Integer count; digit text above 2^53; VALUE error on overflow. */
export function schroeder_small(n: number): Cell {
  return call(() => result(engine().f64.schroederSmall(integer(n, "n", MAX_U32))));
}
/** Count small Schroeder paths: 1, 1, 3, 11, 45, 197.
 * @customfunction SCHROEDER_SMALL_U128
 * @param n Integer index, 0 through u32::MAX (4294967295); u128 holds up to n = 54.
 * @returns Integer count; digit text above 2^53; VALUE error on overflow. */
export function schroeder_small_u128(n: number): Cell {
  return call(() => result(engine().f64.schroederSmallU128(integer(n, "n", MAX_U32))));
}
/** Count alternating permutations (Euler zigzag number): 1, 1, 1, 2, 5, 16, 61.
 * @customfunction ZIGZAG
 * @param n Integer index, 0 through u32::MAX (4294967295); u64 holds up to n = 24.
 * @returns Integer count; digit text above 2^53; VALUE error on overflow. */
export function zigzag(n: number): Cell {
  return call(() => {
    const index = integer(n, "n", MAX_U32);
    return result(engine().f64.zigzag(index, zigzagWork(index)));
  });
}
/** Count alternating permutations (Euler zigzag number): 1, 1, 1, 2, 5, 16, 61.
 * @customfunction ZIGZAG_U128
 * @param n Integer index, 0 through u32::MAX (4294967295); u128 holds up to n = 38.
 * @returns Integer count; digit text above 2^53; VALUE error on overflow. */
export function zigzag_u128(n: number): Cell {
  return call(() => {
    const index = integer(n, "n", MAX_U32);
    return result(engine().f64.zigzagU128(index, zigzagWork(index)));
  });
}
/** Give the work size that ZIGZAG, BERNOULLI and GENOCCHI use for index n: 2 (n + 1) entries.
 * @customfunction ZIGZAG_WORK_LEN
 * @param n Integer index, 0 through u32::MAX (4294967295).
 * @returns Integer entry count; digit text above 2^53. */
export function zigzag_work_len(n: number): Cell {
  return call(() => result(engine().f64.zigzagWorkLen(integer(n, "n", MAX_U32))));
}
/** Give the Bernoulli number B(n) as a reduced fraction, with B(1) = -1/2.
 * @customfunction BERNOULLI
 * @param n Integer index, 0 through u32::MAX (4294967295); exact up to n = 38.
 * @returns One row: numerator, then denominator; digit text above 2^53; VALUE error on overflow. */
export function bernoulli(n: number): Cell[][] {
  return call(() => {
    const index = integer(n, "n", MAX_U32);
    const fraction = engine().f64.bernoulli(index, zigzagWork(index));
    return [[signedResult(fraction.numerator), result(fraction.denominator)]];
  });
}
/** Give the Genocchi number G(n) = 2 (1 - 2^n) B(n): 0, 1, -1, 0, 1, 0, -3.
 * @customfunction GENOCCHI
 * @param n Integer index, 0 through u32::MAX (4294967295); exact up to n = 38.
 * @returns Integer; digit text above magnitude 2^53; VALUE error on overflow. */
export function genocchi(n: number): Cell {
  return call(() => {
    const index = integer(n, "n", MAX_U32);
    return signedResult(engine().f64.genocchi(index, zigzagWork(index)));
  });
}
/** Give the work size that PRIME_COUNT uses for x: 2 (floor(sqrt(x)) + 1) entries.
 * @customfunction PRIME_COUNT_WORK_LEN
 * @param x Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer entry count; digit text above 2^53. */
export function prime_count_work_len(x: number): Cell {
  return call(() => result(engine().f64.primeCountWorkLen(BigInt(integer(x, "x", MAX_N)))));
}
/** Count the primes up to x.
 * @customfunction PRIME_COUNT
 * @param x Integer value, 0 through 70000000000000 (the work memory has at most 16777216 entries).
 * @returns Integer count; digit text above 2^53. */
export function prime_count(x: number): Cell {
  return call(() => {
    const value = BigInt(integer(x, "x", 7e13));
    return result(engine().f64.primeCount(value, Number(engine().f64.primeCountWorkLen(value))));
  });
}
/** Apply the binomial transform to terms indexed from zero.
 * @customfunction BINOMIAL_TRANSFORM
 * @param a Integer range in i128, row by row, at most 128 terms.
 * @param out Integer output length, at least the input length, at most 16777216.
 * @returns Column of integer terms; digit text above magnitude 2^53. */
export function binomial_transform(a: number[][], out: number): Cell[][] {
  return call(() =>
    column(engine().f64.binomialTransform(range(a, "a", true), length(out, "out"))),
  );
}
/** Invert the binomial transform of terms indexed from zero.
 * @customfunction INVERSE_BINOMIAL_TRANSFORM
 * @param a Integer range in i128, row by row, at most 128 terms.
 * @param out Integer output length, at least the input length, at most 16777216.
 * @returns Column of integer terms; digit text above magnitude 2^53. */
export function inverse_binomial_transform(a: number[][], out: number): Cell[][] {
  return call(() =>
    column(engine().f64.inverseBinomialTransform(range(a, "a", true), length(out, "out"))),
  );
}
/** Apply the Moebius transform to terms indexed from one.
 * @customfunction MOBIUS_TRANSFORM
 * @param a Integer range in i128, row by row, indexed from one.
 * @param out Integer output length, at least the input length, at most 16777216.
 * @returns Column of integer terms; digit text above magnitude 2^53. */
export function mobius_transform(a: number[][], out: number): Cell[][] {
  return call(() => column(engine().f64.mobiusTransform(range(a, "a", true), length(out, "out"))));
}
/** Invert the Moebius transform by summing over divisors.
 * @customfunction INVERSE_MOBIUS_TRANSFORM
 * @param a Integer range in i128, row by row, indexed from one.
 * @param out Integer output length, at least the input length, at most 16777216.
 * @returns Column of integer terms; digit text above magnitude 2^53. */
export function inverse_mobius_transform(a: number[][], out: number): Cell[][] {
  return call(() =>
    column(engine().f64.inverseMobiusTransform(range(a, "a", true), length(out, "out"))),
  );
}
