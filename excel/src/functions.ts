import { SequencesError, STATUS } from "../../wasm/js/sequences.js";
import { call as excelCall, engine, integer, result } from "./engine.ts";

// Core statuses include an argument position above the low-byte error kind.
function call<T>(fn: () => T): T {
  return excelCall(() => {
    try {
      return fn();
    } catch (error: unknown) {
      if (error instanceof SequencesError)
        throw new SequencesError(
          error.status & 255,
          error.code,
          error.input,
          error.reason,
          error.detail,
        );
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
function column(values: readonly bigint[]): Cell[][] {
  return values.map((value) => [value < -(2n ** 53n) ? value.toString() : result(value)]);
}
/**
 * Count distinct prime factors.
 * @customfunction OMEGA
 * @param n Integer count, 1 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer count of distinct prime factors.
 */
export function omega(n: number): number {
  return call(() => engine().f64.omega(BigInt(integer(n, "n", MAX_N, 1))));
}
/**
 * Count prime factors with multiplicity.
 * @customfunction BIG_OMEGA
 * @param n Integer count, 1 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer count of prime factors.
 */
export function big_omega(n: number): number {
  return call(() => engine().f64.bigOmega(BigInt(integer(n, "n", MAX_N, 1))));
}
/**
 * Count k-element subsets of n elements.
 * @customfunction BINOMIAL
 * @param n Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @param k Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function binomial(n: number, k: number): Cell {
  return call(() =>
    result(engine().f64.binomial(BigInt(integer(n, "n", MAX_N)), BigInt(integer(k, "k", MAX_N)))),
  );
}
/**
 * Return the n-th Catalan number.
 * @customfunction CATALAN
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function catalan(n: number): Cell {
  return call(() => result(engine().f64.catalan(integer(n, "n", MAX_U32))));
}
/**
 * Count partitions of an n-element set.
 * @customfunction BELL
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function bell(n: number): Cell {
  return call(() => result(engine().f64.bell(integer(n, "n", MAX_U32))));
}
/**
 * Count partitions into k nonempty sets.
 * @customfunction STIRLING2
 * @param n Integer element count, 0 through 65535.
 * @param k Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function stirling2(n: number, k: number): Cell {
  return call(() =>
    result(engine().f64.stirling2(integer(n, "n", MAX_U32), integer(k, "k", MAX_U32))),
  );
}
/**
 * Count permutations with k cycles (unsigned).
 * @customfunction STIRLING1
 * @param n Integer element count, 0 through 65535.
 * @param k Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function stirling1(n: number, k: number): Cell {
  return call(() =>
    result(engine().f64.stirling1(integer(n, "n", MAX_U32), integer(k, "k", MAX_U32))),
  );
}
/**
 * Count permutations of n elements.
 * @customfunction FACTORIAL
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function factorial(n: number): Cell {
  return call(() => result(engine().f64.factorial(integer(n, "n", MAX_U32))));
}
/**
 * Multiply every second integer through n.
 * @customfunction DOUBLE_FACTORIAL
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function double_factorial(n: number): Cell {
  return call(() => result(engine().f64.doubleFactorial(integer(n, "n", MAX_U32))));
}
/**
 * Count permutations with no fixed points.
 * @customfunction SUBFACTORIAL
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function subfactorial(n: number): Cell {
  return call(() => result(engine().f64.subfactorial(integer(n, "n", MAX_U32))));
}
/**
 * Return the n-th s-gonal number.
 * @customfunction POLYGONAL
 * @param s Integer side count, 3 through u32::MAX (4294967295).
 * @param n Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function polygonal(s: number, n: number): Cell {
  return call(() =>
    result(engine().f64.polygonal(integer(s, "s", MAX_U32, 3), BigInt(integer(n, "n", MAX_N)))),
  );
}
/**
 * Sum s-gonal numbers through index n.
 * @customfunction PYRAMIDAL
 * @param s Integer side count, 3 through u32::MAX (4294967295).
 * @param n Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function pyramidal(s: number, n: number): Cell {
  return call(() =>
    result(engine().f64.pyramidal(integer(s, "s", MAX_U32, 3), BigInt(integer(n, "n", MAX_N)))),
  );
}
/**
 * Return the Fibonacci number with F(0) = 0 and F(1) = 1.
 * @customfunction FIBONACCI
 * @param n Integer index or count, 0 through u32::MAX (4294967295).
 * @returns Exact integer count or term; digit text above 2^53.
 */
export function fibonacci(n: number): Cell {
  return call(() => result(engine().f64.fibonacci(integer(n, "n", MAX_U32))));
}
/**
 * Find the index of an s-gonal number.
 * @customfunction POLYGONAL_INDEX
 * @param s Integer side count, 3 through u32::MAX (4294967295).
 * @param x Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048.
 * @returns Integer index; NUM error when no index exists; digit text above 2^53.
 */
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
/**
 * Find the shortest linear recurrence over the prime field GF(p).
 * @customfunction BERLEKAMP_MASSEY
 * @param seq Integer residue range, row by row; each value from 0 through p - 1.
 * @param p Integer prime, 2 through u64::MAX; largest Excel input 2^64 - 2048.
 * @param out Integer buffer length, at least the number N of residues, at most 16777216.
 * @param work Integer scratch length, at least 2 N + 2, at most 16777216.
 * @returns Column of integer recurrence coefficients; digit text above 2^53.
 */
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
/**
 * Apply the Euler transform to an integer sequence indexed from one.
 * @customfunction EULER_TRANSFORM
 * @param a Integer range in i128, row by row, indexed from one.
 * @param out Integer output length, at least the input length, at most 16777216.
 * @param work Integer scratch length, at least the input length, at most 16777216.
 * @returns Column of exact integer terms; digit text for magnitudes above 2^53.
 */
export function euler_transform(a: number[][], out: number, work: number): Cell[][] {
  return call(() =>
    column(
      engine().f64.eulerTransform(range(a, "a", true), length(out, "out"), length(work, "work")),
    ),
  );
}
/**
 * Recover the integer sequence from its Euler transform, indexed from one.
 * @customfunction INVERSE_EULER_TRANSFORM
 * @param b Integer range in i128, row by row, indexed from one.
 * @param out Integer output length, at least the input length, at most 16777216.
 * @param work Integer scratch length, at least the input length, at most 16777216.
 * @returns Column of exact integer terms; digit text for magnitudes above 2^53.
 */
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
