import assert from "node:assert/strict";
import { test } from "node:test";
import * as functions from "../src/functions.ts";

await test("Given arithmetic bindings, when loaded, then all 17 new custom functions exist", (): void => {
  for (const name of [
    "omega",
    "big_omega",
    "berlekamp_massey",
    "binomial",
    "catalan",
    "bell",
    "stirling2",
    "stirling1",
    "factorial",
    "double_factorial",
    "subfactorial",
    "polygonal",
    "pyramidal",
    "polygonal_index",
    "euler_transform",
    "inverse_euler_transform",
    "fibonacci",
  ]) {
    assert.equal(typeof Reflect.get(functions, name), "function", name);
  }
});

import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/sequences.js";
import type { Argument, Result } from "../../wasm/js/sequences.js";
import { setEngine } from "../src/engine.ts";
import { bitsNumber, fixtures, numberBits } from "./lib/fixtures.ts";

type Cell = number | string;
type ExcelFunction = (...args: (number | number[][])[]) => Cell | Cell[][];

function outputBits(value: Cell | Cell[][], name: string): bigint[] {
  const scalar = (cell: Cell): bigint => BigInt(cell);
  if (Array.isArray(value)) {
    const cells = value.flat().map(scalar);
    if (name === "berlekamp_massey") return [numberBits(cells.length), ...cells];
    return cells.flatMap((cell): bigint[] => [
      BigInt.asUintN(64, cell),
      BigInt.asUintN(64, cell >> 64n),
    ]);
  }
  if (["mobius", "omega", "big_omega"].includes(name)) return [numberBits(Number(value))];
  return name === "polygonal_index" ? [numberBits(1), scalar(value)] : [scalar(value)];
}

await test("Given native fixture rows, when bound functions run, then bits and Excel faults agree", async (): Promise<void> => {
  const rows = await fixtures();
  const path = process.env.RICEMATH_SEQUENCES_WASM;
  assert.ok(path, "RICEMATH_SEQUENCES_WASM must name the wasm module");
  const wrapper = await load(await readFile(path));
  let replayed = 0;
  let injected = 0;
  const unbound = new Map<string, number>();
  for (const row of rows) {
    const fn = Reflect.get(functions, row.name) as ExcelFunction | undefined;
    if (!fn) {
      unbound.set(row.name, (unbound.get(row.name) ?? 0) + 1);
      continue;
    }
    const args = row.args.map((arg): number | number[][] =>
      Array.isArray(arg) ? [arg.map(Number)] : Number(arg),
    );
    const exact = row.args.every((arg): boolean =>
      (Array.isArray(arg) ? arg : [arg]).every((x): boolean => BigInt(Number(x)) === x),
    );
    const abiArgs = row.args.map((arg, i): Argument => {
      if (Array.isArray(arg)) return arg;
      // Numeric u32 arguments remain numbers; integer ABI slots use bigint.
      const wide =
        ["totient", "mobius", "divisor_count", "omega", "big_omega", "binomial"].includes(
          row.name,
        ) ||
        (row.name === "divisor_sigma" && i === 1) ||
        (["polygonal", "pyramidal", "polygonal_index", "berlekamp_massey"].includes(row.name) &&
          i === 1);
      return wide ? arg : Number(arg);
    });
    setEngine(wrapper);
    if (!exact) {
      // Replay exact ABI inputs through the output adapter; Excel cannot express these inputs.
      args.forEach((arg, i): void => {
        if (typeof arg === "number" && arg >= 2 ** 64) args[i] = 2 ** 64 - 2048;
      });
      const f64 = new Proxy(wrapper.f64, {
        get: (_target, member): unknown => {
          assert.equal(
            member,
            row.name.replace(/_([a-z])/gu, (_match: string, c: string): string => c.toUpperCase()),
          );
          return (): Result => wrapper.f64.call(row.name, abiArgs);
        },
      });
      setEngine({ ...wrapper, f64 });
      injected++;
    }
    const none =
      row.name === "polygonal_index" && row.status === 0 && bitsNumber(row.bits[0] ?? 0n) === 0;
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
  assert.equal(
    new Set(
      rows
        .filter((row): boolean => Reflect.has(functions, row.name))
        .map((row): string => row.name),
    ).size,
    21,
  );
  console.log(
    `Excel replay: ${String(replayed)} bound rows with equal bits or mapped errors (${String(injected)} exact-input injections); ${String(rows.length - replayed)} not bound`,
    Object.fromEntries(unbound),
  );
});
