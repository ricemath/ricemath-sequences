import assert from "node:assert/strict";
import { test } from "node:test";
import * as functions from "../src/functions.ts";
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/sequences.js";
import type { Argument, Result } from "../../wasm/js/sequences.js";
import { setEngine } from "../src/engine.ts";
import { bitsNumber, fixtures, numberBits } from "./lib/fixtures.ts";
type Cell = number | string;
type ExcelFunction = (...args: (number | number[][])[]) => Cell | boolean | Cell[][];
function outputBits(value: Cell | boolean | Cell[][], name: string): bigint[] {
  const scalar = (cell: Cell): bigint => BigInt(cell);
  const wide = (cell: bigint): bigint[] => [
    BigInt.asUintN(64, cell),
    BigInt.asUintN(64, cell >> 64n),
  ];
  if (typeof value === "boolean") return [numberBits(Number(value))];
  if (Array.isArray(value)) {
    const cells = value.flat().map(scalar);
    if (name === "berlekamp_massey") return [numberBits(cells.length), ...cells];
    if (name === "guess_linear_recurrence")
      return [numberBits(1), numberBits(cells.length), ...cells.flatMap(wide)];
    return [
      "fibonacci_into",
      "partitions_into",
      "distinct_partitions_into",
      "primes_into",
    ].includes(name)
      ? cells
      : cells.flatMap(wide);
  }
  if (["mobius", "omega", "big_omega"].includes(name)) return [numberBits(Number(value))];
  if (name === "fibonacci_index") return [numberBits(1), numberBits(Number(value))];
  if (name === "linear_recurrence_nth") return wide(scalar(value));
  return name === "polygonal_index" ? [numberBits(1), scalar(value)] : [scalar(value)];
}
function abiArgs(name: string, args: (bigint | bigint[])[]): Argument[] {
  return args.map((arg, i): Argument => {
    if (Array.isArray(arg)) return arg;
    // Numeric u32 arguments remain numbers; integer ABI slots use bigint.
    const wide =
      ["totient", "mobius", "divisor_count", "omega", "big_omega", "binomial"].includes(name) ||
      ["fibonacci_index", "is_prime", "next_prime", "prev_prime"].includes(name) ||
      (["linear_recurrence_nth", "linear_recurrence_nth_mod"].includes(name) && i === 2) ||
      (name === "linear_recurrence_nth_mod" && i === 3) ||
      (name === "divisor_sigma" && i === 1) ||
      (["polygonal", "pyramidal", "polygonal_index", "berlekamp_massey"].includes(name) && i === 1);
    return wide ? arg : Number(arg);
  });
}
await test("Given native fixture rows, when bound functions run, then bits and Excel faults agree", async (): Promise<void> => {
  const rows = await fixtures();
  const path = process.env.RICEMATH_SEQUENCES_WASM;
  assert.ok(path, "RICEMATH_SEQUENCES_WASM must name the wasm module");
  const wrapper = await load(await readFile(path));
  let replayed = 0;
  let injected = 0;
  for (const row of rows) {
    const fn = Reflect.get(functions, row.name) as ExcelFunction | undefined;
    assert.ok(fn, `missing custom function: ${row.name}`);
    const args = row.args.map((arg): number | number[][] =>
      Array.isArray(arg) ? [arg.map(Number)] : Number(arg),
    );
    const exact = row.args.every((arg): boolean =>
      (Array.isArray(arg) ? arg : [arg]).every((x): boolean => BigInt(Number(x)) === x),
    );
    setEngine(wrapper);
    if (!exact) {
      // Replay exact ABI inputs through the output adapter; Excel cannot express these inputs.
      args.forEach((arg, i): void => {
        if (typeof arg === "number" && arg >= 2 ** 64) args[i] = 2;
        if (Array.isArray(arg)) args[i] = arg.map((row): number[] => row.map((): number => 0));
      });
      const member = row.name.replace(/_([a-z])/gu, (_match: string, c: string): string =>
        c.toUpperCase(),
      );
      setEngine({
        ...wrapper,
        f64: {
          ...wrapper.f64,
          [member]: (): Result => wrapper.f64.call(row.name, abiArgs(row.name, row.args)),
        },
      });
      injected++;
    }
    const none =
      ["polygonal_index", "fibonacci_index", "guess_linear_recurrence"].includes(row.name) &&
      row.status === 0 &&
      bitsNumber(row.bits[0] ?? 0n) === 0;
    if (row.status !== 0 || none) {
      const code =
        (row.status & 255) === 1 || (row.status & 255) === 3 || none ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(...args),
        (error: unknown): boolean => error instanceof Error && error.message.startsWith(code),
        `${row.name}: ${String(row.status)}`,
      );
    } else {
      assert.deepEqual(outputBits(fn(...args), row.name), row.bits, row.name);
    }
    replayed++;
  }
  setEngine(wrapper);
  assert.equal(replayed, rows.length);
  console.log(
    `Excel replay: ${String(replayed)} bound rows with equal bits or mapped errors (${String(injected)} exact-input injections); ${String(rows.length - replayed)} not bound`,
  );
});
await test("Given Excel ranges and invalid numbers, when dispatched, then row order and input checks hold", (): void => {
  assert.deepEqual(functions.euler_transform([[1, 1], [1]], 3, 3), [[1], [2], [3]]);
  for (const n of [NaN, Infinity, -1, 0.5, 2 ** 32]) {
    assert.throws(() => functions.factorial(n), /#NUM!.*n/);
    assert.throws(() => functions.fibonacci(n), /#NUM!.*n/);
  }
  assert.throws(() => functions.euler_transform([[Infinity]], 1, 1), /#NUM!.*a/);
  assert.throws(() => functions.berlekamp_massey([[0]], 4, 1, 4), /#NUM!.*p/);
});

function bindings(members: readonly string[], available: object, source: string): void {
  for (const member of members.filter((name): boolean => name !== "call")) {
    const name = member.replace(/[A-Z]/gu, (c): string => `_${c.toLowerCase()}`);
    assert.equal(
      typeof Reflect.get(available, name),
      "function",
      `missing custom function: ${member}`,
    );
    assert.equal(
      source.match(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "gu"))?.length,
      1,
      `missing or duplicate custom function: ${member}`,
    );
  }
}
await test("Given a wrapper member, when checking bindings, then each has one custom function or a named failure", async (): Promise<void> => {
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const members = Object.keys(
    (await load(await readFile(process.env.RICEMATH_SEQUENCES_WASM ?? ""))).f64,
  );
  bindings(members, functions, source);
  for (const member of members.filter((name): boolean => name !== "call")) {
    const name = member.replace(/[A-Z]/gu, (c): string => `_${c.toLowerCase()}`);
    const missing = { ...functions, [name]: undefined };
    assert.throws(
      () => {
        bindings(members, missing, source);
      },
      (error: unknown): boolean => error instanceof Error && error.message.includes(member),
    );
  }
  assert.throws(() => {
    bindings(["futureMember"], functions, source);
  }, /futureMember/);
});
