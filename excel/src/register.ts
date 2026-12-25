import { load } from "../../wasm/js/sequences.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (typeof functions)[keyof typeof functions]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  TOTIENT: functions.totient,
  MOBIUS: functions.mobius,
  DIVISOR_COUNT: functions.divisor_count,
  DIVISOR_SIGMA: functions.divisor_sigma,
  OMEGA: functions.omega,
  BIG_OMEGA: functions.big_omega,
  BINOMIAL: functions.binomial,
  CATALAN: functions.catalan,
  BELL: functions.bell,
  STIRLING2: functions.stirling2,
  STIRLING1: functions.stirling1,
  FACTORIAL: functions.factorial,
  DOUBLE_FACTORIAL: functions.double_factorial,
  SUBFACTORIAL: functions.subfactorial,
  POLYGONAL: functions.polygonal,
  PYRAMIDAL: functions.pyramidal,
  FIBONACCI: functions.fibonacci,
  POLYGONAL_INDEX: functions.polygonal_index,
  BERLEKAMP_MASSEY: functions.berlekamp_massey,
  EULER_TRANSFORM: functions.euler_transform,
  INVERSE_EULER_TRANSFORM: functions.inverse_euler_transform,
  LUCAS: functions.lucas,
  FIBONACCI_INTO: functions.fibonacci_into,
  FIBONACCI_INDEX: functions.fibonacci_index,
  GUESS_LINEAR_RECURRENCE: functions.guess_linear_recurrence,
  LINEAR_RECURRENCE_NTH: functions.linear_recurrence_nth,
  LINEAR_RECURRENCE_NTH_MOD: functions.linear_recurrence_nth_mod,
  PARTITIONS_INTO: functions.partitions_into,
  DISTINCT_PARTITIONS_INTO: functions.distinct_partitions_into,
  IS_PRIME: functions.is_prime,
  NEXT_PRIME: functions.next_prime,
  PREV_PRIME: functions.prev_prime,
  PRIMES_INTO: functions.primes_into,
  NTH_PRIME: functions.nth_prime,
  MOTZKIN: functions.motzkin,
  MOTZKIN_U128: functions.motzkin_u128,
  SCHROEDER_LARGE: functions.schroeder_large,
  SCHROEDER_LARGE_U128: functions.schroeder_large_u128,
  SCHROEDER_SMALL: functions.schroeder_small,
  SCHROEDER_SMALL_U128: functions.schroeder_small_u128,
  ZIGZAG: functions.zigzag,
  ZIGZAG_U128: functions.zigzag_u128,
  ZIGZAG_WORK_LEN: functions.zigzag_work_len,
  BERNOULLI: functions.bernoulli,
  GENOCCHI: functions.genocchi,
  PRIME_COUNT_WORK_LEN: functions.prime_count_work_len,
  PRIME_COUNT: functions.prime_count,
  BINOMIAL_TRANSFORM: functions.binomial_transform,
  INVERSE_BINOMIAL_TRANSFORM: functions.inverse_binomial_transform,
  MOBIUS_TRANSFORM: functions.mobius_transform,
  INVERSE_MOBIUS_TRANSFORM: functions.inverse_mobius_transform,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_sequences_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
