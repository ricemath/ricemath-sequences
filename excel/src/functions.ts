import { call, engine, integer, result } from "./engine.ts";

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
