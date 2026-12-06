import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sequences.js";
import type { Argument, Result } from "../../wasm/js/sequences.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { numberBits } from "./lib/fixtures.ts";
type Input = number | number[][];
type Output = number | string | boolean | Output[];
const path = process.env.RICEMATH_SEQUENCES_WASM;
assert.ok(path, "RICEMATH_SEQUENCES_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);
const cases: [string, Input[], Argument[]][] = [];
for (const n of [0, 80]) {
  cases.push(["lucas", [n], [n]], ["fibonacci_into", [n], [n]]);
}
for (const x of [0, 144]) cases.push(["fibonacci_index", [x], [BigInt(x)]]);
for (const seq of [[], [0, 1, 1, 2, 3, 5]]) {
  cases.push([
    "guess_linear_recurrence",
    [[seq], seq.length, 5 * seq.length + 2],
    [seq.map(BigInt), seq.length, 5 * seq.length + 2],
  ]);
}
for (const n of [0, 80]) {
  cases.push([
    "linear_recurrence_nth",
    [[[1, 1]], [[0, -1]], n, 2],
    [[1n, 1n], [0n, -1n], BigInt(n), 2],
  ]);
  cases.push([
    "linear_recurrence_nth_mod",
    [[[1, 1]], [[0, 1]], n, 100, 8],
    [[1n, 1n], [0n, 1n], BigInt(n), 100n, 8],
  ]);
}
for (const name of ["partitions_into", "distinct_partitions_into", "primes_into"]) {
  for (const n of [0, 100]) cases.push([name, [n], [n]]);
}
for (const name of ["is_prime", "next_prime", "prev_prime"]) {
  for (const n of [4, 17]) cases.push([name, [n], [BigInt(n)]]);
}
for (const n of [1, 20]) cases.push(["nth_prime", [n], [n]]);
for (const name of [
  "binomial_transform",
  "inverse_binomial_transform",
  "mobius_transform",
  "inverse_mobius_transform",
]) {
  for (const a of [[], [1, -2, 2 ** 54, -4]])
    cases.push([name, [[a], a.length + 1], [a.map(BigInt), a.length + 1]]);
}
function encoded(value: Output | Result): unknown {
  if (Array.isArray(value)) return value.flat().map((cell): unknown => encoded(cell));
  if (typeof value === "bigint")
    return value < -(2n ** 53n) || value > 2n ** 53n ? value.toString() : numberBits(Number(value));
  return typeof value === "number" ? numberBits(value) : value;
}
await test("Given two valid inputs per new function, when Excel calls wasm, then every result bit agrees", (): void => {
  assert.equal(cases.length, 34);
  for (const [name, args, abi] of cases) {
    const fn = Reflect.get(functions, name) as ((...args: Input[]) => Output) | undefined;
    assert.ok(fn, `missing custom function: ${name}`);
    const member = name.replace(/_([a-z])/gu, (_match: string, c: string): string =>
      c.toUpperCase(),
    );
    const native = Reflect.get(wrapper.f64, member) as (...args: Argument[]) => Result;
    const actual = fn(...args);
    const expected = native(...abi);
    if (Array.isArray(actual))
      assert.ok(
        actual.every((row): boolean => Array.isArray(row) && row.length === 1),
        name,
      );
    assert.deepEqual(encoded(actual), encoded(expected), name);
  }
});
await test("Given an error input per module, when dispatched, then Excel reports its mapped fault", (): void => {
  const errors: [string, Input[], RegExp][] = [
    ["lucas", [94], /#VALUE!/],
    ["guess_linear_recurrence", [[[1, 2]], 0, 12], /#NUM!.*out/],
    ["linear_recurrence_nth", [[[]], [[]], 0, 0], /#NUM!.*coeffs/],
    ["partitions_into", [418], /#VALUE!/],
    ["prev_prime", [2], /#NUM!/],
    ["binomial_transform", [[[1]], 0], /#NUM!.*out/],
    ["fibonacci_index", [4], /#NUM!/],
    ["guess_linear_recurrence", [[[1]], 1, 7], /#NUM!/],
    ["is_prime", [Infinity], /#NUM!.*n/],
    ["mobius_transform", [[[0.5]], 1], /#NUM!.*a/],
  ];
  for (const [name, args, error] of errors) {
    const fn = Reflect.get(functions, name) as (...args: Input[]) => Output;
    assert.throws(() => fn(...args), error, name);
  }
});
