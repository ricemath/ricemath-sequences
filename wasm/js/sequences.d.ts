/** Exact integer bindings; bigint values never pass through floating arithmetic. */
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; OVERFLOW: 2; NO_VALUE: 3;
  NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
export interface ErrorDetail {
  readonly code: number; readonly set: number; readonly expected: bigint; readonly found: bigint;
  readonly index: bigint; readonly expected_value: number; readonly found_value: number;
  readonly field: string; readonly reason: string;
}
export class SequencesError extends Error {
  constructor(status: number, code: string, input?: string, reason?: string, detail?: Readonly<ErrorDetail> | null);
  status: number; code: string; input: string; reason: string; detail: Readonly<ErrorDetail> | null;
}
export type Argument = number | bigint | readonly bigint[];
export type Result = bigint | number | boolean | null | readonly bigint[];
export interface Functions {
  call(name: string, args: readonly Argument[]): Result;
  totient(n: bigint): bigint;
  mobius(n: bigint): number;
  divisorCount(n: bigint): bigint;
  divisorSigma(k: number, n: bigint): bigint;
  omega(n: bigint): number;
  bigOmega(n: bigint): number;
  binomial(n: bigint, k: bigint): bigint;
  catalan(n: number): bigint;
  bell(n: number): bigint;
  stirling2(n: number, k: number): bigint;
  stirling1(n: number, k: number): bigint;
  berlekampMassey(seq: readonly bigint[], p: bigint, out: number, work: number): readonly bigint[];
  factorial(n: number): bigint;
  doubleFactorial(n: number): bigint;
  subfactorial(n: number): bigint;
  polygonal(s: number, n: bigint): bigint;
  pyramidal(s: number, n: bigint): bigint;
  polygonalIndex(s: number, x: bigint): bigint | null;
  eulerTransform(a: readonly bigint[], out: number, work: number): readonly bigint[];
  inverseEulerTransform(b: readonly bigint[], out: number, work: number): readonly bigint[];
  fibonacci(n: number): bigint;
  lucas(n: number): bigint;
  fibonacciInto(out: number): readonly bigint[];
  fibonacciIndex(x: bigint): number | null;
  guessLinearRecurrence(seq: readonly bigint[], out: number, work: number): readonly bigint[] | null;
  linearRecurrenceNth(coeffs: readonly bigint[], init: readonly bigint[], n: bigint, work: number): bigint;
  linearRecurrenceNthMod(coeffs: readonly bigint[], init: readonly bigint[], n: bigint, p: bigint, work: number): bigint;
  partitionsInto(out: number): readonly bigint[];
  distinctPartitionsInto(out: number): readonly bigint[];
  primesInto(out: number): readonly bigint[];
  isPrime(n: bigint): boolean;
  nextPrime(n: bigint): bigint;
  prevPrime(n: bigint): bigint;
  nthPrime(n: number): bigint;
  binomialTransform(a: readonly bigint[], out: number): readonly bigint[];
  inverseBinomialTransform(a: readonly bigint[], out: number): readonly bigint[];
  mobiusTransform(a: readonly bigint[], out: number): readonly bigint[];
  inverseMobiusTransform(a: readonly bigint[], out: number): readonly bigint[];
  motzkin(n: number): bigint;
  motzkinU128(n: number): bigint;
  schroederLarge(n: number): bigint;
  schroederLargeU128(n: number): bigint;
  schroederSmall(n: number): bigint;
  schroederSmallU128(n: number): bigint;
  zigzag(n: number, work: number): bigint;
  zigzagU128(n: number, work: number): bigint;
  zigzagWorkLen(n: number): bigint;
  bernoulli(n: number, work: number): Fraction;
  genocchi(n: number, work: number): bigint;
  primeCountWorkLen(x: bigint): bigint;
  primeCount(x: bigint, work: number): bigint;
}
/** A reduced fraction; the denominator is positive. */
export interface Fraction { readonly numerator: bigint; readonly denominator: bigint; }
export interface Sequences {
  readonly version: string; readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[]; readonly f64: Functions;
}
/** With no argument, load the .wasm file packaged next to sequences.js (Node: file read; browser: fetch). */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Sequences>;
