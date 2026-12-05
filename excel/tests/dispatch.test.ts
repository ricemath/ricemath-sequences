import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, SequencesError, STATUS } from "../../wasm/js/sequences.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { totient, mobius, divisor_count, divisor_sigma } from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization fails", (): void => {
  assert.throws(() => engine(), /engine.*initialized/i);
});

const path = process.env.RICEMATH_SEQUENCES_WASM;
assert.ok(path, "RICEMATH_SEQUENCES_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("Given valid integers, when dispatched, then wrapper results agree exactly", (): void => {
  assert.equal(engine(), wrapper);
  for (const n of [1, 2, 6, 12, 97, 65536]) {
    assert.equal(BigInt(totient(n)), wrapper.f64.totient(BigInt(n)));
    assert.equal(mobius(n), wrapper.f64.mobius(BigInt(n)));
    assert.equal(BigInt(divisor_count(n)), wrapper.f64.divisorCount(BigInt(n)));
    for (const k of [0, 1, 2]) {
      assert.equal(BigInt(divisor_sigma(k, n)), wrapper.f64.divisorSigma(k, BigInt(n)));
    }
  }
  assert.equal(typeof divisor_sigma(60, 2), "string");
  assert.equal(BigInt(divisor_sigma(60, 2)), wrapper.f64.divisorSigma(60, 2n));
});

await test("Given invalid integers, when dispatched, then NUM names the input", (): void => {
  for (const n of [0, -1, 1.5, NaN, Infinity, 2 ** 64]) {
    for (const fn of [totient, mobius, divisor_count]) {
      assert.throws(() => fn(n), /#NUM!.*n/);
    }
    assert.throws(() => divisor_sigma(1, n), /#NUM!.*n/);
  }
  for (const k of [-1, 0.5, NaN, Infinity, 2 ** 32]) {
    assert.throws(() => divisor_sigma(k, 1), /#NUM!.*k/);
  }
  assert.equal(divisor_sigma(2 ** 32 - 1, 1), 1);
  assert.throws(() => divisor_sigma(128, 2), /#VALUE!/);
});

await test("Given wrapper faults, when mapped, then Excel codes and factory are used", (): void => {
  const cases: readonly (readonly [number, string])[] = [
    [STATUS.INVALID_INPUT, "#NUM!"],
    [STATUS.NO_VALUE, "#NUM!"],
    [STATUS.OVERFLOW, "#VALUE!"],
    [STATUS.BAD_CALL, "#VALUE!"],
    [STATUS.PANIC, "#VALUE!"],
  ];
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  try {
    for (const [status, code] of cases) {
      assert.throws(
        (): never =>
          call((): never => {
            throw new SequencesError(status, "fault", "n", "reason");
          }),
        (error: unknown): boolean => error instanceof Error && error.message.includes(`${code}: n`),
      );
    }
    const original = new TypeError("unrelated");
    assert.throws(
      (): never =>
        call((): never => {
          throw original;
        }),
      (error: unknown): boolean => error === original,
    );
    assert.equal(
      call((): number => 7),
      7,
    );
  } finally {
    setErrorFactory();
  }
});
